//! Field-name completion inside `follow_back(Schema, "...")`

use lsp_types::{CompletionItem, CompletionItemKind};
use typedown_lang::db::derived::evaluate::evaluate_typ::evaluate_typ;
use typedown_lang::db::derived::name_resolver::members::members;
use typedown_lang::db::types::{Scope, ScopeKind, TdStaticTyp};
use typedown_lang::syntax::ast::{AstNode, CallExpr, IdentLit};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;
use typedown_types::istr::IStr;

use crate::core::utils::ast::find_ancestor;
use crate::lsp::service::utils::cursor::CursorContext;

/// Suggest declared field names of the target schema passed as the first argument to `follow_back`
pub(super) fn complete_field_arg(ctx: &CursorContext, call_node: &RedNode) -> Vec<CompletionItem> {
  let Some(call_expr) = CallExpr::cast(call_node.clone()) else {
    return vec![];
  };
  let Some(first_arg) = call_expr.args().into_iter().next() else {
    return vec![];
  };
  let schema_name = IdentLit::cast(first_arg.syntax().clone())
    .and_then(|ident| ident.value())
    .unwrap_or_else(|| first_arg.syntax().text());
  let schema_key = IStr::new(schema_name.as_str().trim());

  let scope = Scope::new(ctx.db, ScopeKind::Project(ctx.project));
  let Some(symbol) = members(ctx.db, scope)
    .value(ctx.db)
    .members
    .get(&schema_key)
    .copied()
  else {
    return vec![];
  };
  let Some(typ) = evaluate_typ(ctx.db, symbol).value(ctx.db).typ.clone() else {
    return vec![];
  };
  let Some(schema) = typ.as_td_schema_typ() else {
    return vec![];
  };

  schema_field_completions(ctx, schema)
}

/// Suggest declared field names of the receiver `node_set<T>`'s element schema inside `follow("...")`
pub(super) fn complete_follow_field_arg(
  ctx: &CursorContext,
  call_node: &RedNode,
) -> Vec<CompletionItem> {
  let Some(binary_node) = find_ancestor(call_node, SyntaxKind::BinaryExpr) else {
    return vec![];
  };
  let Some(binary) = typedown_lang::syntax::ast::BinaryExpr::cast(binary_node) else {
    return vec![];
  };
  let Some(lhs) = binary.left() else {
    return vec![];
  };
  let project_node =
    typedown_lang::db::types::ProjectRedNode::new(ctx.project, ctx.file, lhs.syntax().clone());
  let Some(receiver_typ) =
    typedown_lang::db::derived::typechecker::actual_node_typ::actual_node_typ(ctx.db, project_node)
      .value(ctx.db)
      .typ
      .clone()
  else {
    return vec![];
  };
  let Some(schema) = receiver_typ.as_td_schema_typ() else {
    return vec![];
  };
  let target_schema = unwrap_node_set_element_schema(ctx.db, schema).unwrap_or(*schema);
  schema_field_completions(ctx, &target_schema)
}

// Extract the element schema T from a `node_set<T>` schema using its `first() -> T | null` signature
fn unwrap_node_set_element_schema<'db>(
  db: &'db typedown_lang::db::TypedownDatabase,
  schema: &typedown_lang::db::types::TdSchemaTyp<'db>,
) -> Option<typedown_lang::db::types::TdSchemaTyp<'db>> {
  let first_func = schema.value(db).vtable.get(&IStr::constant_first())?;
  let return_typ = first_func.value(db).signature.value(db).ret.resolve(db)?;
  if let Some(element) = return_typ.as_td_schema_typ() {
    return Some(*element);
  }
  if let Some(sum) = return_typ.as_td_sum_typ() {
    for member in &sum.value(db).members {
      if let Some(member_typ) = member.resolve(db)
        && let Some(element) = member_typ.as_td_schema_typ()
      {
        return Some(*element);
      }
    }
  }
  None
}

fn schema_field_completions(
  ctx: &CursorContext,
  schema: &typedown_lang::db::types::TdSchemaTyp,
) -> Vec<CompletionItem> {
  let inside_str = find_ancestor(&ctx.node, SyntaxKind::StringLit).is_some();

  let mut items: Vec<CompletionItem> = schema
    .value(ctx.db)
    .fields
    .iter()
    .map(|(field_name, descriptor)| {
      let detail = descriptor
        .field_typ
        .resolve(ctx.db)
        .map(|field_typ| field_typ.display_name(ctx.db));
      let insert_text = if inside_str {
        field_name.to_string()
      } else {
        format!("\"{field_name}\"")
      };
      CompletionItem {
        label: field_name.to_string(),
        kind: Some(CompletionItemKind::FIELD),
        detail,
        insert_text: Some(insert_text),
        ..Default::default()
      }
    })
    .collect();

  items.sort_by(|left, right| left.label.cmp(&right.label));
  items
}
