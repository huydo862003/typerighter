//! Tracked query to get the actual (bottom-up) type of an AST node
// This is the idea of bidirectional typechecking

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::get_builtin_typs::{
  get_bool_typ, get_date_typ, get_datetime_typ, get_func_typ, get_list_typ, get_lit_typ,
  get_math_typ, get_null_typ, get_number_typ, get_obj_typ, get_string_typ, get_sum_typ,
  get_time_typ,
};
use crate::db::derived::get_vault_config::get_vault_config;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::derived::name_resolver::referee::referee;
use crate::db::derived::typechecker::expected_node_typ::expected_node_typ;
use crate::db::derived::typechecker::get_symbol_typ::{get_symbol_typ, infer_param_typ_from_body};
use crate::db::types::derived::obj_system::{
  TdProductTyp, TdStaticTyp, is_valid_iso_date, is_valid_iso_datetime, is_valid_iso_time,
};
use crate::db::types::{
  Binder, BuiltinMacroKind, FuncSignature, LazyTyp, LitValue, ProjectRedNode, Symbol, SymbolKind,
  TdBoundVariableTyp, TdDictTyp, TdFreeVariableTyp, TdListTyp, TdMetatypeInstanceTyp, TdSchemaTyp,
  TdTypEnum, TypParams, TypResult, Variance,
};
use crate::db::types::{File, Project};
use crate::db::utils::is_typ_file;
use crate::db::utils::resolve_fref_path;
use crate::syntax::ast::{
  AstNode, CallExpr, ClosureExpr, DictLit, Expr, IdentLit, IndexExpr, NumberLit, PostfixExpr,
  SourceFile, StringLit, YamlFrontmatter, YamlMapping, YamlOpKind,
};
use crate::syntax::diagnostic::*;
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;
use typedown_incremental::query_derived;
use typedown_types::either::Either;
use typedown_types::istr::IStr;

mod schema;

// Infer the type of an AST node bottom-up from its structure
// Exception: closures read expected(closure) to get param types
#[query_derived(TypedownDatabase)]
pub fn actual_node_typ<'db>(
  db: &'db TypedownDatabase,
  project_node: ProjectRedNode,
) -> TypResult<'db> {
  if project_node
    .file
    .value(db)
    .handle
    .path()
    .is_some_and(|path| is_typ_file(path))
  {
    return schema::actual_node_typ_schema(db, project_node);
  }

  actual_node_typ_content(db, project_node)
}

pub(super) fn actual_node_typ_content<'db>(
  db: &'db TypedownDatabase,
  project_node: ProjectRedNode,
) -> TypResult<'db> {
  let node = project_node.node.clone();
  let project = project_node.project;
  let file = project_node.file;

  // SourceFile/YamlFrontmatter: delegate to the frontmatter mapping
  let node = match SourceFile::cast_or_recover(node) {
    Either::Left(source_file) => {
      if let Some(frontmatter) = source_file.frontmatter()
        && let Some(mapping) = frontmatter.mapping()
      {
        let mapping_node = ProjectRedNode::new(project, file, mapping.syntax().clone());
        return actual_node_typ(db, mapping_node).get();
      }
      return TypResult::new(db, None, vec![]);
    }
    Either::Right(node) => node,
  };
  let node = match YamlFrontmatter::cast_or_recover(node) {
    Either::Left(frontmatter) => {
      if let Some(mapping) = frontmatter.mapping() {
        let mapping_node = ProjectRedNode::new(project, file, mapping.syntax().clone());
        return actual_node_typ(db, mapping_node).get();
      }
      return TypResult::new(db, None, vec![]);
    }
    Either::Right(node) => node,
  };

  // IdentLit covers ident references plus YAML null/bool scalars
  let node = match IdentLit::cast_or_recover(node) {
    Either::Left(ident) => {
      return match ident.value().as_deref() {
        Some("null") => TypResult::new(db, Some(get_null_typ(db).get().into()), vec![]),
        Some("true") => TypResult::new(
          db,
          Some(get_lit_typ(db, LitValue::Bool(true)).get().into()),
          vec![],
        ),
        Some("false") => TypResult::new(
          db,
          Some(get_lit_typ(db, LitValue::Bool(false)).get().into()),
          vec![],
        ),
        _ => {
          let resolved = referee(db, project_node).get();
          match resolved.value(db).value {
            Some(symbol) => get_symbol_typ(db, symbol).get(),
            None => TypResult::new(db, None, vec![]),
          }
        }
      };
    }
    Either::Right(node) => node,
  };

  let node = match StringLit::cast_or_recover(node) {
    Either::Left(string_lit) => {
      return if string_lit.is_interpolated() {
        TypResult::new(db, Some(get_string_typ(db).get().into()), vec![])
      } else {
        let syntax = string_lit.syntax();
        let children: Vec<_> = syntax.children().collect();
        let has_text = children.iter().any(|child| {
          matches!(
            child.kind(),
            SyntaxKind::DqStrContent | SyntaxKind::SqStrContent
          ) && !child.text().trim().is_empty()
        });
        if !has_text
          && children
            .iter()
            .any(|child| child.kind() == SyntaxKind::MathLit)
        {
          return TypResult::new(db, Some(get_math_typ(db).get().into()), vec![]);
        }
        let value: String = string_lit
          .fragments()
          .filter_map(|fragment| match fragment {
            Either::Left(string) => Some(string),
            _ => None,
          })
          .collect::<Vec<_>>()
          .concat();
        let typ = if is_valid_iso_datetime(&value) {
          get_datetime_typ(db).get().into()
        } else if is_valid_iso_date(&value) {
          get_date_typ(db).get().into()
        } else if is_valid_iso_time(&value) {
          get_time_typ(db).get().into()
        } else {
          get_lit_typ(db, LitValue::String(value)).get().into()
        };
        TypResult::new(db, Some(typ), vec![])
      };
    }
    Either::Right(node) => node,
  };

  let node = match NumberLit::cast_or_recover(node) {
    Either::Left(number) => {
      let value = number
        .value()
        .map(|value| value.to_string())
        .unwrap_or_default();
      return TypResult::new(
        db,
        Some(get_lit_typ(db, LitValue::Number(value)).get().into()),
        vec![],
      );
    }
    Either::Right(node) => node,
  };

  if node.kind() == SyntaxKind::MathLit {
    return TypResult::new(db, Some(get_math_typ(db).get().into()), vec![]);
  }

  if let Some(expr) = Expr::cast(node) {
    return match expr {
      Expr::YamlMapping(_) | Expr::DictLit(_) => get_mapping_typ(db, project_node),
      Expr::YamlSequence(sequence) => get_sequence_typ(
        db,
        sequence
          .values()
          .map(|expr| ProjectRedNode::new(project, file, expr.syntax().clone()))
          .collect(),
      ),
      Expr::ListLit(list) => get_sequence_typ(
        db,
        list
          .items()
          .filter_map(|item| item.value())
          .map(|expr| ProjectRedNode::new(project, file, expr.syntax().clone()))
          .collect(),
      ),
      Expr::CallExpr(call) => get_call_typ(db, call, project, file),
      Expr::IndexExpr(index) => get_index_typ(db, index, project, file),
      Expr::BinaryExpr(binary) => {
        let op = binary.op().and_then(|op| op.kind());
        match op {
          Some(YamlOpKind::Tag(_)) => {
            // Tag: actual type is the tag symbol's type
            let Some(tag_expr) = binary.left() else {
              return TypResult::new(db, None, vec![]);
            };
            let tag_node = ProjectRedNode::new(project, file, tag_expr.syntax().clone());
            get_tag_typ(db, tag_node)
          }
          Some(YamlOpKind::Dot) => {
            let Some(left_expr) = binary.left() else {
              return TypResult::new(db, None, vec![]);
            };
            let Some(right_expr) = binary.right() else {
              return TypResult::new(db, None, vec![]);
            };
            let left_node = ProjectRedNode::new(project, file, left_expr.syntax().clone());
            let right_node = ProjectRedNode::new(project, file, right_expr.syntax().clone());
            get_field_access_typ(db, left_node, right_node)
          }
          Some(op_kind) => get_binary_op_typ(db, op_kind),
          None => TypResult::new(db, None, vec![]),
        }
      }
      Expr::PrefixExpr(prefix) => {
        let op = prefix.op().and_then(|op| op.kind());
        get_prefix_typ(db, op)
      }
      Expr::PostfixExpr(postfix) => {
        let op_text = postfix
          .op()
          .map(|op| op.syntax().text())
          .unwrap_or_default();
        get_postfix_typ(db, &op_text, postfix, project, file)
      }
      Expr::ClosureExpr(_) => get_closure_typ(db, project_node),
      Expr::CodeLit(_) => TypResult::new(db, Some(get_string_typ(db).get().into()), vec![]),
      Expr::ParenExpr(paren) => {
        let Some(inner) = paren.expr() else {
          return TypResult::new(db, None, vec![]);
        };
        let inner_node = ProjectRedNode::new(project, file, inner.syntax().clone());
        actual_node_typ(db, inner_node).get()
      }
      // Literals that were matched above but Expr covers them too
      Expr::NumberLit(_) | Expr::StringLit(_) | Expr::MathLit(_) | Expr::IdentLit(_) => {
        unreachable!("handled above before Expr::cast")
      }
    };
  }

  TypResult::new(db, None, vec![])
}

fn get_mapping_typ<'db>(db: &'db TypedownDatabase, project_node: ProjectRedNode) -> TypResult<'db> {
  let node = project_node.node.clone();
  let project = project_node.project;
  let file = project_node.file;

  // Collect entries from YamlMapping or DictLit
  let entries: Vec<(String, ProjectRedNode)> = match YamlMapping::cast_or_recover(node) {
    Either::Left(mapping) => mapping
      .entries()
      .map(|(key, value)| {
        (
          key,
          ProjectRedNode::new(project, file, value.syntax().clone()),
        )
      })
      .collect(),
    Either::Right(node) => {
      if let Some(dict) = DictLit::cast(node) {
        dict
          .entries()
          .filter_map(|expr| {
            let (key, value) = expr.entry()?;
            Some((
              key,
              ProjectRedNode::new(project, file, value.syntax().clone()),
            ))
          })
          .collect()
      } else {
        return TypResult::new(db, None, vec![]);
      }
    }
  };

  // If _type is present, resolve the schema
  for (key, value_node) in &entries {
    if key == "_type" {
      let resolved = referee(db, value_node.clone()).get();
      if let Some(symbol) = resolved.value(db).value {
        return evaluate_typ(db, symbol).get();
      }
      let red_node = &value_node.node;
      let (trimmed_offset, trimmed_len) = red_node.trimmed_range();
      return TypResult::new(
        db,
        None,
        vec![
          TdDiagnosticKind::UnresolvedSchema {
            name: red_node.text(),
          }
          .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        ],
      );
    }
  }

  // If the parent field's declared type contains a schema, infer this mapping as that schema
  let parent_field_name = get_parent_field_name(&project_node.node);
  let expected = parent_field_name.and_then(|name| TdSchemaTyp::builtin_field_typ(db, &name));
  let schema_candidates: Vec<TdSchemaTyp> = match expected.as_ref() {
    Some(TdTypEnum::TdSchemaTyp(schema)) => vec![*schema],
    Some(TdTypEnum::TdSumTyp(sum)) => sum
      .value(db)
      .members
      .iter()
      .filter_map(|member| {
        member
          .resolve(db)
          .and_then(|resolved| resolved.as_td_schema_typ().copied())
      })
      .collect(),
    _ => vec![],
  };

  let entry_keys: HashSet<&str> = entries.iter().map(|(key, _)| key.as_str()).collect();

  for schema in &schema_candidates {
    let schema_fields = schema.get_fields(db);
    let all_keys_known = entry_keys
      .iter()
      .all(|key| key.starts_with('_') || schema_fields.contains_key(&IStr::new(key)));
    if all_keys_known {
      return TypResult::new(db, Some((*schema).into()), vec![]);
    }
  }

  // No _type and no schema expected: infer a structural shape from the entries
  let mut diagnostics = vec![];
  let mut fields = BTreeMap::new();
  for (key, value_node) in entries {
    let field_result = actual_node_typ(db, value_node).get();
    diagnostics.extend(field_result.value(db).diagnostics.iter().cloned());
    if let Some(typ) = field_result.value(db).typ.clone() {
      fields.insert(IStr::new(&key), LazyTyp::eager(typ));
    }
  }
  TypResult::new(
    db,
    Some(TdProductTyp::new(db, None, fields).into()),
    diagnostics,
  )
}

fn get_tag_typ<'db>(db: &'db TypedownDatabase, tag_node: ProjectRedNode) -> TypResult<'db> {
  let resolved = referee(db, tag_node.clone()).get();
  match resolved.value(db).value {
    Some(symbol) => evaluate_typ(db, symbol).get(),
    None => {
      let red_node = &tag_node.node;
      let (trimmed_offset, trimmed_len) = red_node.trimmed_range();
      TypResult::new(
        db,
        None,
        vec![
          TdDiagnosticKind::UnresolvedSchema {
            name: red_node.text(),
          }
          .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        ],
      )
    }
  }
}

fn get_prefix_typ<'db>(db: &'db TypedownDatabase, op: Option<YamlOpKind>) -> TypResult<'db> {
  match op {
    Some(YamlOpKind::Minus) | Some(YamlOpKind::Plus) => {
      TypResult::new(db, Some(get_number_typ(db).get().into()), vec![])
    }
    Some(YamlOpKind::Tilde) => TypResult::new(db, Some(get_bool_typ(db).get().into()), vec![]),
    _ => TypResult::new(db, None, vec![]),
  }
}

fn get_postfix_typ<'db>(
  db: &'db TypedownDatabase,
  op_text: &str,
  postfix: PostfixExpr,
  project: Project,
  file: File,
) -> TypResult<'db> {
  match op_text {
    "?" => {
      let Some(operand_expr) = postfix.expr() else {
        return TypResult::new(db, None, vec![]);
      };
      let operand_node = ProjectRedNode::new(project, file, operand_expr.syntax().clone());
      actual_node_typ(db, operand_node).get()
    }
    _ => TypResult::new(db, None, vec![]),
  }
}

fn get_field_access_typ<'db>(
  db: &'db TypedownDatabase,
  left_node: ProjectRedNode,
  right_node: ProjectRedNode,
) -> TypResult<'db> {
  let left_result = actual_node_typ(db, left_node).get();
  let mut diagnostics = left_result.value(db).diagnostics.clone();
  let left_typ = match left_result.value(db).typ.clone() {
    Some(typ) => typ,
    None => return TypResult::new(db, None, diagnostics),
  };
  let field_name = match IdentLit::cast(right_node.node.clone()).and_then(|ident| ident.value()) {
    Some(name) => name,
    None => return TypResult::new(db, None, diagnostics),
  };
  match left_typ.lookup_field_typ(db, &field_name) {
    Some(typ) => TypResult::new(db, Some(typ), diagnostics),
    None => {
      let red_node = &right_node.node;
      let (trimmed_offset, trimmed_len) = red_node.trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::UnknownField {
          field: field_name,
          on_typ: left_typ.display_name(db),
        }
        .into_error(trimmed_offset, trimmed_offset + trimmed_len),
      );
      TypResult::new(db, None, diagnostics)
    }
  }
}

fn get_binary_op_typ<'db>(db: &'db TypedownDatabase, op: YamlOpKind) -> TypResult<'db> {
  match op {
    YamlOpKind::Plus
    | YamlOpKind::Minus
    | YamlOpKind::Mul
    | YamlOpKind::Div
    | YamlOpKind::Mod
    | YamlOpKind::Pow => TypResult::new(db, Some(get_number_typ(db).get().into()), vec![]),
    YamlOpKind::Eq
    | YamlOpKind::NotEq
    | YamlOpKind::Lt
    | YamlOpKind::Gt
    | YamlOpKind::LtEq
    | YamlOpKind::GtEq
    | YamlOpKind::And
    | YamlOpKind::Or => TypResult::new(db, Some(get_bool_typ(db).get().into()), vec![]),
    _ => TypResult::new(db, None, vec![]),
  }
}

fn get_sequence_typ<'db>(db: &'db TypedownDatabase, items: Vec<ProjectRedNode>) -> TypResult<'db> {
  let mut diagnostics = vec![];
  let mut arms = vec![];

  for item in items {
    let item_result = actual_node_typ(db, item).get();
    diagnostics.extend(item_result.value(db).diagnostics.iter().cloned());
    if let Some(typ) = item_result.value(db).typ.clone() {
      arms.push(LazyTyp::eager(typ));
    }
  }

  let element = if arms.len() == 1 {
    arms.into_iter().next().unwrap()
  } else {
    LazyTyp::eager(get_sum_typ(db, arms.into_iter().collect()).get().into())
  };
  let list_typ = get_list_typ(db)
    .get()
    .instantiate(db, vec![element])
    .value(db)
    .typ
    .clone();
  TypResult::new(db, Some(list_typ), diagnostics)
}

fn get_call_typ<'db>(
  db: &'db TypedownDatabase,
  call: CallExpr,
  project: crate::db::types::Project,
  file: crate::db::types::File,
) -> TypResult<'db> {
  let Some(callee_expr) = call.callee() else {
    return TypResult::new(db, None, vec![]);
  };
  let callee_node = ProjectRedNode::new(project, file, callee_expr.syntax().clone());

  // Check if callee is a macro
  let resolved = referee(db, callee_node.clone()).get();
  if let Some(symbol) = resolved.value(db).value
    && let SymbolKind::BuiltinMacro(kind) = symbol.value(db).kind
  {
    let arg_nodes: Vec<ProjectRedNode> = call
      .args()
      .into_iter()
      .map(|expr| ProjectRedNode::new(project, file, expr.syntax().clone()))
      .collect();
    return get_macro_call_typ(db, kind, call.syntax(), arg_nodes);
  }

  let callee_result = actual_node_typ(db, callee_node).get();
  let mut diagnostics = callee_result.value(db).diagnostics.clone();
  let callee_typ = match callee_result.value(db).typ.clone() {
    Some(typ) => typ,
    None => return TypResult::new(db, None, diagnostics),
  };

  let arg_typs: Vec<TdTypEnum> = call
    .args()
    .into_iter()
    .filter_map(|arg| {
      let node = ProjectRedNode::new(project, file, arg.syntax().clone());
      actual_node_typ(db, node).get().value(db).typ.clone()
    })
    .collect();

  let call_result = callee_typ.call_typ(db, arg_typs);
  let (call_offset, call_len) = call.syntax().trimmed_range();
  for kind in call_result.diagnostics {
    diagnostics.push(kind.into_error(call_offset, call_len));
  }
  if let Some(signature) = call_result.signature {
    return TypResult::new(db, signature.value(db).ret.clone().resolve(db), diagnostics);
  }

  TypResult::new(db, None, diagnostics)
}

fn get_macro_call_typ<'db>(
  db: &'db TypedownDatabase,
  kind: BuiltinMacroKind,
  call_node: &RedNode,
  args: Vec<ProjectRedNode>,
) -> TypResult<'db> {
  match kind {
    BuiltinMacroKind::Fref => get_fref_typ(db, call_node, args),
  }
}

// fref("file.td") returns link[T] where T is the target file's schema type
fn get_fref_typ<'db>(
  db: &'db TypedownDatabase,
  call_node: &RedNode,
  args: Vec<ProjectRedNode>,
) -> TypResult<'db> {
  if args.len() != 1 {
    let (trimmed_offset, trimmed_len) = call_node.trimmed_range();
    return TypResult::new(
      db,
      None,
      vec![
        TdDiagnosticKind::WrongArgCount {
          expected: 1,
          got: args.len(),
        }
        .into_error(trimmed_offset, trimmed_offset + trimmed_len),
      ],
    );
  }

  let arg_node = args[0].clone();
  let red_node = &arg_node.node;
  let (trimmed_offset, trimmed_len) = red_node.trimmed_range();

  // Argument must be a plain (non-interpolated) string literal
  let path_string = match StringLit::cast(red_node.clone()) {
    Some(string_lit) if !string_lit.is_interpolated() => string_lit
      .fragments()
      .filter_map(|fragment| match fragment {
        Either::Left(string) => Some(string),
        _ => None,
      })
      .collect::<Vec<_>>()
      .concat(),
    _ => {
      return TypResult::new(
        db,
        None,
        vec![
          TdDiagnosticKind::ArgTypMismatch {
            expected: "string".to_string(),
          }
          .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        ],
      );
    }
  };

  let project = arg_node.project;
  let project_value = project.value(db);
  let files = &project_value.files;
  let root_dir = get_vault_config(db, project)
    .get()
    .value(db)
    .root_dir
    .clone();
  let file_dir = arg_node
    .file
    .value(db)
    .handle
    .path()
    .and_then(|parent| parent.parent().map(|diagnostic| diagnostic.to_path_buf()))
    .unwrap_or_else(|| root_dir.clone());
  let target_path = resolve_fref_path(&path_string, &file_dir, &root_dir);

  let target_file = match target_path.and_then(|path| files.get(&path)) {
    Some(file) => *file,
    None => {
      return TypResult::new(
        db,
        None,
        vec![
          TdDiagnosticKind::UnresolvedFileRef { path: path_string }
            .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        ],
      );
    }
  };
  let target_symbol = file_symbol(db, project, target_file).get();

  match target_symbol.value(db).value {
    Some(symbol) => get_symbol_typ(db, symbol).get(),
    None => TypResult::new(
      db,
      None,
      vec![
        TdDiagnosticKind::UnresolvedSchema { name: path_string }
          .into_error(trimmed_offset, trimmed_offset + trimmed_len),
      ],
    ),
  }
}

fn get_index_typ<'db>(
  db: &'db TypedownDatabase,
  index: IndexExpr,
  project: Project,
  file: File,
) -> TypResult<'db> {
  let Some(base_expr) = index.expr() else {
    return TypResult::new(db, None, vec![]);
  };
  let base_node = ProjectRedNode::new(project, file, base_expr.syntax().clone());
  let expr_result = actual_node_typ(db, base_node.clone()).get();
  let mut diagnostics = expr_result.value(db).diagnostics.clone();

  let expr_typ = match expr_result.value(db).typ.clone() {
    Some(typ) => typ,
    None => return TypResult::new(db, None, diagnostics),
  };

  // Generic instantiation: if the base ident resolves to a generic type, use that
  let expr_typ = if expr_typ.arity(db) == 0
    && IdentLit::cast(base_expr.syntax().clone()).is_some()
    && let Some(symbol) = referee(db, base_node).get().value(db).value
    && let Some(typ) = evaluate_typ(db, symbol).get().value(db).typ.clone()
    && typ.arity(db) > 0
  {
    typ
  } else {
    expr_typ
  };

  let index_nodes: Vec<ProjectRedNode> = index
    .indices()
    .into_iter()
    .map(|expr| ProjectRedNode::new(project, file, expr.syntax().clone()))
    .collect();

  let first_index_node = index_nodes.first().cloned();

  if expr_typ.arity(db) > 0 {
    let mut arg_typs = vec![];
    for index_node in index_nodes {
      let index_result = actual_node_typ(db, index_node).get();
      diagnostics.extend(index_result.value(db).diagnostics.iter().cloned());
      match index_result.value(db).typ.clone() {
        Some(typ) => arg_typs.push(typ),
        None => return TypResult::new(db, None, diagnostics),
      }
    }
    let instantiate_result =
      expr_typ.instantiate(db, arg_typs.into_iter().map(LazyTyp::eager).collect());
    diagnostics.extend(instantiate_result.value(db).diagnostics.iter().cloned());
    return TypResult::new(
      db,
      Some(instantiate_result.value(db).typ.clone()),
      diagnostics,
    );
  }

  let key_typ = first_index_node
    .and_then(|node| actual_node_typ(db, node).get().value(db).typ.clone())
    .unwrap_or_else(|| get_number_typ(db).get().into());

  if let Some(signature) = expr_typ.index_typ(db, &key_typ) {
    return TypResult::new(db, signature.value(db).ret.clone().resolve(db), diagnostics);
  }

  TypResult::new(db, None, diagnostics)
}

// Generalize free variables back to bound variables (free -> bound)
fn generalize_free_variables<'db>(
  db: &'db TypedownDatabase,
  typ: &TdTypEnum<'db>,
  mapping: &HashMap<TdFreeVariableTyp<'db>, TdBoundVariableTyp<'db>>,
) -> TdTypEnum<'db> {
  match typ {
    TdTypEnum::TdFreeVariableTyp(free_variable) => {
      if let Some(bound) = mapping.get(free_variable) {
        (*bound).into()
      } else {
        typ.clone()
      }
    }
    TdTypEnum::TdFuncTyp(func) => {
      let signature = func.value(db).signature;
      let new_params: Vec<LazyTyp<'db>> = signature
        .value(db)
        .params
        .iter()
        .filter_map(|param| {
          let resolved = param.resolve(db)?;
          Some(LazyTyp::eager(generalize_free_variables(
            db, &resolved, mapping,
          )))
        })
        .collect();
      let new_ret = signature
        .value(db)
        .ret
        .resolve(db)
        .map(|resolved| LazyTyp::eager(generalize_free_variables(db, &resolved, mapping)))
        .unwrap_or(signature.value(db).ret.clone());
      get_func_typ(
        db,
        FuncSignature::new(db, signature.value(db).typ_params, new_params, new_ret),
      )
      .get()
      .into()
    }
    TdTypEnum::TdListTyp(list) => {
      if let Some(element) = list.element(db).and_then(|element| element.resolve(db)) {
        let substituted = generalize_free_variables(db, &element, mapping);
        return TdListTyp::new(db, Some(LazyTyp::eager(substituted))).into();
      }
      typ.clone()
    }
    TdTypEnum::TdDictTyp(dict) => {
      let new_key = dict
        .value(db)
        .key_typ
        .as_ref()
        .and_then(|key| key.resolve(db))
        .map(|key| LazyTyp::eager(generalize_free_variables(db, &key, mapping)));
      let new_value = dict
        .value(db)
        .value_typ
        .as_ref()
        .and_then(|value| value.resolve(db))
        .map(|value| LazyTyp::eager(generalize_free_variables(db, &value, mapping)));
      if new_key.is_some() || new_value.is_some() {
        return TdDictTyp::new(db, new_key, new_value).into();
      }
      typ.clone()
    }
    TdTypEnum::TdProductTyp(product) => {
      let new_fields: BTreeMap<IStr, LazyTyp<'db>> = product
        .value(db)
        .fields
        .clone()
        .into_iter()
        .map(|(name, lazy)| {
          let substituted = lazy
            .resolve(db)
            .map(|resolved| LazyTyp::eager(generalize_free_variables(db, &resolved, mapping)))
            .unwrap_or(lazy);
          (name, substituted)
        })
        .collect();
      TdProductTyp::new(db, None, new_fields).into()
    }
    TdTypEnum::TdSumTyp(sum) => {
      let new_members: Vec<LazyTyp<'db>> = sum
        .value(db)
        .members
        .iter()
        .map(|member| {
          member
            .resolve(db)
            .map(|resolved| LazyTyp::eager(generalize_free_variables(db, &resolved, mapping)))
            .unwrap_or_else(|| member.clone())
        })
        .collect();
      get_sum_typ(db, new_members).get().into()
    }
    // Existential variables should not appear in closure return types
    TdTypEnum::TdExistentialVariableTyp(_) => typ.clone(),
    // Self-contained, no free variables inside
    TdTypEnum::TdExistentialTyp(_) => typ.clone(),
    TdTypEnum::TdMetatypeInstanceTyp(instance) => {
      let inner = instance.value(db).inner.clone();
      let substituted = generalize_free_variables(db, &inner, mapping);
      if substituted == inner {
        typ.clone()
      } else {
        TdMetatypeInstanceTyp::new(db, substituted).into()
      }
    }
    // Primitives
    _ => typ.clone(),
  }
}

// actual(closure) = fn(params, return from actual(body))
// When expected type provides param types, use those, otherwise infer from body usage

fn get_closure_typ<'db>(db: &'db TypedownDatabase, project_node: ProjectRedNode) -> TypResult<'db> {
  let closure = match ClosureExpr::cast(project_node.node.clone()) {
    Some(closure) => closure,
    None => return TypResult::new(db, None, vec![]),
  };

  let project = project_node.project;
  let file = project_node.file;

  let params: Vec<String> = match closure.params() {
    Some(Either::Left(param_list)) => param_list
      .params()
      .filter_map(|param| param.value())
      .collect(),
    Some(Either::Right(ident)) => ident.value().map(|node| vec![node]).unwrap_or_default(),
    None => vec![],
  };

  let body_expr = match closure.body() {
    Some(body) => body,
    None => return TypResult::new(db, None, vec![]),
  };

  let expected = expected_node_typ(db, project_node.clone())
    .get()
    .value(db)
    .typ
    .clone();
  let param_typs: Vec<TdTypEnum> = match expected {
    Some(TdTypEnum::TdFuncTyp(func)) => {
      let lazy_typs = func.value(db).signature.value(db).params.clone();
      if lazy_typs.len() != params.len() {
        let (trimmed_offset, trimmed_len) = project_node.node.trimmed_range();
        return TypResult::new(
          db,
          None,
          vec![
            TdDiagnosticKind::WrongArgCount {
              expected: lazy_typs.len(),
              got: params.len(),
            }
            .into_error(trimmed_offset, trimmed_offset + trimmed_len),
          ],
        );
      }
      lazy_typs
        .iter()
        .filter_map(|lazy| lazy.resolve(db))
        .collect()
    }
    _ => {
      // No expected type: infer each param type from body usage
      // Params with no inferred type become generic type variables
      params
        .iter()
        .enumerate()
        .map(|(index, param_name)| {
          let param_symbol = Symbol::new(
            db,
            SymbolKind::FuncParam(project, file, project_node.clone(), param_name.clone()),
          );
          match infer_param_typ_from_body(db, project, file, body_expr.syntax(), param_symbol) {
            Some(typ) => {
              // Instantiate callee's bound variable to free variable with its upper bound
              if let TdTypEnum::TdBoundVariableTyp(bound) = &typ {
                let new_bound = TdBoundVariableTyp::new(
                  db,
                  Binder::Closure(project_node.clone()),
                  index,
                  (*bound).value(db).upper_bound.clone(),
                  Variance::Covariant,
                );
                TdFreeVariableTyp::new(db, new_bound, project_node.clone()).into()
              } else {
                typ
              }
            }
            None => {
              let new_bound = TdBoundVariableTyp::new(
                db,
                Binder::Closure(project_node.clone()),
                index,
                LazyTyp::eager(get_obj_typ(db).get().into()),
                Variance::Covariant,
              );
              TdFreeVariableTyp::new(db, new_bound, project_node.clone()).into()
            }
          }
        })
        .collect()
    }
  };

  let body_node = ProjectRedNode::new(project, file, body_expr.syntax().clone());
  let body_result = actual_node_typ(db, body_node).get();
  let ret = match body_result.value(db).typ.clone() {
    Some(typ) => typ,
    None => return TypResult::new(db, None, body_result.value(db).diagnostics.clone()),
  };

  let mut bound_variables: Vec<TdBoundVariableTyp> = vec![];
  let mut free_to_bound: HashMap<TdFreeVariableTyp, TdBoundVariableTyp> = HashMap::new();
  let param_typs: Vec<TdTypEnum> = param_typs
    .into_iter()
    .enumerate()
    .map(|(index, typ)| {
      if let TdTypEnum::TdFreeVariableTyp(free_variable) = &typ {
        let upper_bound = (*free_variable)
          .value(db)
          .bound_origin
          .value(db)
          .upper_bound
          .clone();
        let bound_variable = TdBoundVariableTyp::new(
          db,
          Binder::Closure(project_node.clone()),
          index,
          upper_bound,
          Variance::Covariant,
        );
        bound_variables.push(bound_variable);
        free_to_bound.insert(*free_variable, bound_variable);
        bound_variable.into()
      } else {
        typ
      }
    })
    .collect();
  let ret = generalize_free_variables(db, &ret, &free_to_bound);
  let typ_params = if bound_variables.is_empty() {
    None
  } else {
    Some(TypParams::new(db, bound_variables, vec![]))
  };

  let lazy_params: Vec<LazyTyp> = param_typs.into_iter().map(LazyTyp::eager).collect();
  let signature = FuncSignature::new(db, typ_params, lazy_params, LazyTyp::eager(ret));
  let func_typ = get_func_typ(db, signature).get();
  TypResult::new(
    db,
    Some(func_typ.into()),
    body_result.value(db).diagnostics.clone(),
  )
}

fn get_parent_field_name(node: &RedNode) -> Option<String> {
  let value_node = node.parent()?;
  if value_node.kind() != SyntaxKind::YamlMappingEntryValue {
    return None;
  }
  let entry_node = value_node.parent()?;
  if entry_node.kind() != SyntaxKind::YamlMappingEntry {
    return None;
  }
  Some(
    entry_node
      .children()
      .find(|child| child.kind() == SyntaxKind::YamlMappingEntryKey)?
      .text(),
  )
}

#[cfg(test)]
mod tests;
