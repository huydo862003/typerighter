//! Tracked query for typechecking
use typedown_types::istr::IStr;
// I think this is the idea of bidirectional typechecking

use crate::db::derived::typechecker::expected_node_typ::expected_node_typ;
use crate::syntax::diagnostic::*;
use typedown_incremental::query_derived;
use typedown_types::HashSet;

use crate::db::TypedownDatabase;
use crate::db::derived::check_custom_components::check_custom_components;
use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::get_builtin_typs::{get_bool_typ, get_null_typ, get_number_typ};
use crate::db::derived::name_resolver::referee::referee;
use crate::db::derived::typechecker::actual_node_typ::actual_node_typ;

use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::typecheck::{is_nullable, is_subtyp_of};
use crate::db::types::{
  File, LazyTyp, Project, ProjectRedNode, TdSchemaTyp, TdTypEnum, TypecheckResult,
};
use crate::db::utils::is_typ_file;
use crate::syntax::ast::{
  AstNode, Expr, IdentLit, InterpFragment, SourceFile, YamlFrontmatter, YamlMapping, YamlOpKind,
};
use crate::syntax::red::RedNode;
use typedown_types::either::Either;

mod schema;

#[query_derived(TypedownDatabase)]
pub fn typecheck<'db>(
  db: &'db TypedownDatabase,
  project_node: ProjectRedNode,
) -> TypecheckResult<'db> {
  if project_node
    .file
    .value(db)
    .handle
    .path()
    .is_some_and(|path| is_typ_file(path))
  {
    return schema::typecheck_schema(db, project_node);
  }

  let node = project_node.node.clone();

  // SourceFile: delegate to frontmatter mapping, then typecheck markdown body
  if let Some(source_file) = SourceFile::cast(node.clone()) {
    let mut diagnostics = typecheck_frontmatter(db, &project_node, source_file.frontmatter());
    if let Some(body) = source_file.body() {
      typecheck_md_body(
        db,
        project_node.project,
        project_node.file,
        body.syntax().clone(),
        &mut diagnostics,
      );
    }
    return TypecheckResult::new(db, diagnostics);
  }
  if let Some(frontmatter) = YamlFrontmatter::cast(node.clone()) {
    if let Some(mapping) = frontmatter.mapping() {
      let mapping_node = ProjectRedNode::new(
        project_node.project,
        project_node.file,
        mapping.syntax().clone(),
      );
      return typecheck(db, mapping_node);
    }
    return TypecheckResult::new(db, vec![]);
  }
  let typ_result = actual_node_typ(db, project_node.clone());
  let mut diagnostics = typ_result.value(db).diagnostics.clone();

  // Use expected type from schema if available, otherwise fall back to inferred type
  let declared_typ = match expected_node_typ(db, project_node.clone())
    .value(db)
    .typ
    .clone()
  {
    Some(typ) => typ,
    None => match typ_result.value(db).typ.clone() {
      Some(typ) => typ,
      None => return TypecheckResult::new(db, diagnostics),
    },
  };

  diagnostics.extend(typecheck_body(db, project_node, &declared_typ));
  TypecheckResult::new(db, diagnostics)
}

// Typecheck a node against an externally provided expected type
pub fn typecheck_with_expected<'db>(
  db: &'db TypedownDatabase,
  project_node: ProjectRedNode,
  expected_typ: &TdTypEnum<'db>,
) -> TypecheckResult<'db> {
  let typ_result = actual_node_typ(db, project_node.clone());
  let mut diagnostics = typ_result.value(db).diagnostics.clone();

  diagnostics.extend(typecheck_body(db, project_node, expected_typ));
  TypecheckResult::new(db, diagnostics)
}

// Validate structure based on the node kind
pub(crate) fn typecheck_body<'db>(
  db: &'db TypedownDatabase,
  project_node: ProjectRedNode,
  declared_typ: &TdTypEnum<'db>,
) -> Vec<TdDiagnostic> {
  let project = project_node.project;
  let file = project_node.file;
  let node = project_node.node.clone();
  let mut diagnostics = vec![];

  // Check mapping nodes (YamlMapping or DictLit)
  if let Some(entries) = project_node.mapping_entries() {
    return check_mapping_fields(db, project_node, &entries, declared_typ);
  }

  // Check sequence nodes (YamlSequence or ListLit)
  if let Some(items) = project_node.sequence_items() {
    return check_sequence(db, declared_typ, items);
  }

  // Dispatch on Expr variants
  let Some(expr) = Expr::cast(node.clone()) else {
    return diagnostics;
  };

  match expr {
    Expr::BinaryExpr(binary) => {
      let op_kind = binary.op().and_then(|op| op.kind());
      match op_kind {
        // Check tag inner matches the tag's schema
        Some(YamlOpKind::Tag(_)) => {
          if let Some(inner_expr) = binary.right() {
            let inner_node = ProjectRedNode::new(project, file, inner_expr.syntax().clone());
            diagnostics.extend(check_tag(db, declared_typ, inner_node));
          }
        }
        // Check binary operand types
        _ => {
          if let Some(op_kind) = binary.op().and_then(|op| op.kind())
            && let (Some(left), Some(right)) = (binary.left(), binary.right())
          {
            let left_node = ProjectRedNode::new(project, file, left.syntax().clone());
            let right_node = ProjectRedNode::new(project, file, right.syntax().clone());
            diagnostics.extend(check_binary(db, op_kind, left_node, right_node));
          }
        }
      }
    }
    // Check call arity and arg types against function signature
    Expr::CallExpr(call) => {
      if let Some(callee_expr) = call.callee() {
        let callee_node = ProjectRedNode::new(project, file, callee_expr.syntax().clone());
        let arg_nodes: Vec<_> = call
          .args()
          .into_iter()
          .map(|arg| ProjectRedNode::new(project, file, arg.syntax().clone()))
          .collect();
        diagnostics.extend(check_call(db, callee_node, arg_nodes));
      }
    }
    // Check prefix operand type
    Expr::PrefixExpr(prefix) => {
      if let Some(op_kind) = prefix.op().and_then(|op| op.kind())
        && let Some(operand_expr) = prefix.expr()
      {
        let operand_node = ProjectRedNode::new(project, file, operand_expr.syntax().clone());
        diagnostics.extend(check_prefix(db, op_kind, operand_node));
      }
    }
    // Check postfix operand type
    Expr::PostfixExpr(postfix) => {
      let op_text = postfix.op().map(|op| op.syntax().text());
      if let Some(operand_expr) = postfix.expr() {
        let operand_node = ProjectRedNode::new(project, file, operand_expr.syntax().clone());
        diagnostics.extend(check_postfix(
          db,
          op_text.as_ref().map(|text| text.as_str()).unwrap_or(""),
          operand_node,
        ));
      }
    }
    // Check index types against container key types
    Expr::IndexExpr(index) => {
      if let Some(expr_part) = index.expr() {
        let expr_node = ProjectRedNode::new(project, file, expr_part.syntax().clone());
        let index_nodes: Vec<_> = index
          .indices()
          .into_iter()
          .map(|index| ProjectRedNode::new(project, file, index.syntax().clone()))
          .collect();
        diagnostics.extend(check_index(db, expr_node, index_nodes));
      }
    }
    // Recurse into closure body
    Expr::ClosureExpr(closure) => {
      if let Some(body_expr) = closure.body() {
        let body_node = ProjectRedNode::new(project, file, body_expr.syntax().clone());
        let typecheck_result = typecheck(db, body_node);
        diagnostics.extend(typecheck_result.value(db).diagnostics.iter().cloned());
      }
    }
    // Recurse into parenthesized expression
    Expr::ParenExpr(paren) => {
      if let Some(inner_expr) = paren.expr() {
        let inner_node = ProjectRedNode::new(project, file, inner_expr.syntax().clone());
        diagnostics.extend(typecheck_body(db, inner_node, declared_typ));
      }
    }
    // Typecheck each embedded expression in an interpolated string
    Expr::StringLit(string_lit) => {
      for fragment in string_lit.fragments() {
        if let Either::Right(interp) = fragment
          && let Some(expr) = interp.expr()
        {
          let expr_node = ProjectRedNode::new(project, file, expr.syntax().clone());
          let typecheck_result = typecheck(db, expr_node);
          diagnostics.extend(typecheck_result.value(db).diagnostics.iter().cloned());
        }
      }
    }
    _ => {}
  }

  diagnostics
}

// Check custom components and typecheck the frontmatter mapping
pub(crate) fn typecheck_frontmatter(
  db: &TypedownDatabase,
  project_node: &ProjectRedNode,
  frontmatter: Option<YamlFrontmatter>,
) -> Vec<TdDiagnostic> {
  let mut diagnostics = check_custom_components(db, project_node.project, project_node.file)
    .value(db)
    .diagnostics
    .clone();
  if let Some(frontmatter) = frontmatter
    && let Some(mapping) = frontmatter.mapping()
  {
    let mapping_node = ProjectRedNode::new(
      project_node.project,
      project_node.file,
      mapping.syntax().clone(),
    );
    diagnostics.extend(
      typecheck(db, mapping_node)
        .value(db)
        .diagnostics
        .iter()
        .cloned(),
    );
  }
  diagnostics
}

// Walk an MdBody subtree and typecheck each interpolation expression
fn typecheck_md_body(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: RedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
) {
  if let Some(interp) = InterpFragment::cast(node.clone()) {
    if let Some(expr) = interp.expr() {
      let expr_node = ProjectRedNode::new(project, file, expr.syntax().clone());
      diagnostics.extend(
        typecheck(db, expr_node)
          .value(db)
          .diagnostics
          .iter()
          .cloned(),
      );
    }
    return;
  }
  for child in node.children() {
    typecheck_md_body(db, project, file, child, diagnostics);
  }
}

// For nullable types like `schema | null`, extract the non-null member so field lookups work on the underlying type
fn unwrap_nullable<'db>(db: &'db TypedownDatabase, typ: &TdTypEnum<'db>) -> TdTypEnum<'db> {
  if let TdTypEnum::TdSumTyp(sum) = typ {
    let non_null: Vec<_> = sum
      .value(db)
      .members
      .iter()
      .filter_map(|member| member.resolve(db))
      .filter(|resolved| !resolved.is_td_null_typ())
      .collect();
    if non_null.len() == 1 {
      return non_null.into_iter().next().unwrap();
    }
  }
  typ.clone()
}

fn check_mapping_fields<'db>(
  db: &'db TypedownDatabase,
  mapping_node: ProjectRedNode,
  entries: &[(IStr, ProjectRedNode)],
  expected_typ: &TdTypEnum<'db>,
) -> Vec<TdDiagnostic> {
  let mut diagnostics = vec![];
  // For nullable types like `_meta_schema | null`, unwrap to the non-null member so get_fields returns the schema's declared fields
  let effective_typ = unwrap_nullable(db, expected_typ);
  let mut declared_fields = effective_typ.get_fields(db);

  let schema_descriptors = effective_typ
    .as_td_schema_typ()
    .map(|schema| schema.value(db).fields.clone())
    .unwrap_or_default();

  // Collect builtin fields and insert to declared fields
  // Skip _type/_extends (handled separately as schema references)
  for (key, _) in entries {
    if *key == IStr::constant_builtin_type() || *key == IStr::constant_builtin_extends() {
      continue;
    }
    if let Some(builtin_typ) = TdSchemaTyp::builtin_field_typ(db, key.clone()) {
      declared_fields
        .entry(key.clone())
        .or_insert_with(|| LazyTyp::eager(builtin_typ));
    }
  }

  // Type check each entry
  for (key, value_node) in entries {
    // Computed fields are derived by the schema and cannot be assigned on an instance
    if schema_descriptors
      .get(key)
      .is_some_and(|descriptor| descriptor.computed_func.is_some())
    {
      let (key_start, key_len) = YamlMapping::cast(mapping_node.node.clone())
        .and_then(|mapping| mapping.find_entry(key.as_str()))
        .map(|entry| {
          entry
            .key_node()
            .map(|node| node.trimmed_range())
            .unwrap_or_else(|| entry.syntax().trimmed_range())
        })
        .unwrap_or_else(|| value_node.node.trimmed_range());
      diagnostics.push(
        TdDiagnosticKind::ComputedFieldAssignment {
          field: key.to_string(),
          on_typ: effective_typ.display_name(db),
        }
        .into_error(key_start, key_start + key_len),
      );
      continue;
    }

    // _type and _extends require the value to resolve to a schema symbol
    if *key == IStr::constant_builtin_type() || *key == IStr::constant_builtin_extends() {
      let resolved = referee(db, value_node.clone());
      if let Some(symbol) = resolved.value(db).value
        && !symbol.value(db).kind.is_schema()
      {
        let (trimmed_offset, trimmed_len) = value_node.node.trimmed_range();
        diagnostics.push(
          TdDiagnosticKind::FieldTypMismatch {
            field: key.to_string(),
            expected: "schema".to_string(),
          }
          .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        );
      }
      continue;
    }

    if let Some(field_lazy) = declared_fields.get(key) {
      if let Some(field_typ) = field_lazy.resolve(db) {
        // Recursively typecheck the field value
        let typecheck_result = typecheck(db, value_node.clone());
        diagnostics.extend(typecheck_result.value(db).diagnostics.iter().cloned());

        // Check synthesized type against expected field type
        let value_result = actual_node_typ(db, value_node.clone());
        let is_optional = is_nullable(db, &field_typ);

        match value_result.value(db).typ.clone() {
          Some(actual_typ) if !is_subtyp_of(db, &actual_typ, &field_typ) => {
            let (trimmed_offset, trimmed_len) = value_node.node.trimmed_range();
            diagnostics.push(
              TdDiagnosticKind::FieldTypMismatch {
                field: key.to_string(),
                expected: field_typ.display_name(db),
              }
              .into_error(trimmed_offset, trimmed_offset + trimmed_len),
            );
          }
          // Unresolved identifier used as a field value
          None if IdentLit::cast(value_node.node.clone()).is_some() => {
            let (trimmed_offset, trimmed_len) = value_node.node.trimmed_range();
            diagnostics.push(
              TdDiagnosticKind::UnresolvedSchema {
                name: value_node.node.text().as_str().to_string(),
              }
              .into_error(trimmed_offset, trimmed_offset + trimmed_len),
            );
          }
          // Unknown value type on a required field: treat as type mismatch
          None if !is_optional => {
            let (trimmed_offset, trimmed_len) = value_node.node.trimmed_range();
            diagnostics.push(
              TdDiagnosticKind::FieldTypMismatch {
                field: key.to_string(),
                expected: field_typ.display_name(db),
              }
              .into_error(trimmed_offset, trimmed_offset + trimmed_len),
            );
          }
          Some(_) | None => {}
        }
      }
    } else if expected_typ.as_td_schema_typ().is_some() && !key.as_str().starts_with('_') {
      // Excess property: key not declared on the schema; highlight the key node
      let (key_start, key_len) = YamlMapping::cast(mapping_node.node.clone())
        .and_then(|mapping| mapping.find_entry(key.as_str()))
        .map(|entry| {
          entry
            .key_node()
            .map(|node| node.trimmed_range())
            .unwrap_or_else(|| entry.syntax().trimmed_range())
        })
        .unwrap_or_else(|| value_node.node.trimmed_range());

      diagnostics.push(
        TdDiagnosticKind::UnknownField {
          field: key.to_string(),
          on_typ: expected_typ.display_name(db),
        }
        .into_error(key_start, key_start + key_len),
      );
    }
  }

  // Check required fields are present (null values are checked above)
  let (trimmed_offset, trimmed_len) = mapping_node.node.trimmed_range();
  let present_keys: HashSet<&str> = entries.iter().map(|(key, _)| key.as_str()).collect();

  // Fields with defaults or computed values can be omitted
  let optional_fields: HashSet<&str> = schema_descriptors
    .iter()
    .filter_map(|(key, descriptor)| {
      if descriptor.default_value.is_some() || descriptor.computed_func.is_some() {
        Some(key.as_str())
      } else {
        None
      }
    })
    .collect();

  for (field_name, field_lazy) in declared_fields {
    let field_str = field_name.as_str();
    let is_optional = field_lazy
      .resolve(db)
      .is_some_and(|typ| is_nullable(db, &typ))
      || optional_fields.contains(field_str);
    if !is_optional && !present_keys.contains(field_str) {
      diagnostics.push(
        TdDiagnosticKind::MissingRequiredField {
          field: field_name.as_str().to_string(),
        }
        .into_error(trimmed_offset, trimmed_offset + trimmed_len),
      );
    }
  }

  diagnostics
}

fn check_tag<'db>(
  db: &'db TypedownDatabase,
  expected_typ: &TdTypEnum<'db>,
  inner: ProjectRedNode,
) -> Vec<TdDiagnostic> {
  let mut diagnostics = vec![];
  let inner_result = actual_node_typ(db, inner.clone());
  diagnostics.extend(inner_result.value(db).diagnostics.iter().cloned());
  if let Some(actual_typ) = inner_result.value(db).typ.clone()
    && !is_subtyp_of(db, &actual_typ, expected_typ)
  {
    let (trimmed_offset, trimmed_len) = inner.node.trimmed_range();
    diagnostics.push(
      TdDiagnosticKind::TagTypMismatch {
        expected: expected_typ.display_name(db),
      }
      .into_error(trimmed_offset, trimmed_offset + trimmed_len),
    );
  }
  diagnostics
}

fn check_call(
  db: &TypedownDatabase,
  callee: ProjectRedNode,
  args: Vec<ProjectRedNode>,
) -> Vec<TdDiagnostic> {
  let mut diagnostics = vec![];

  let callee_result = actual_node_typ(db, callee.clone());
  diagnostics.extend(callee_result.value(db).diagnostics.iter().cloned());

  let callee_typ = match callee_result.value(db).typ.clone() {
    Some(typ) => typ,
    None => return diagnostics,
  };

  let arg_typs: Vec<TdTypEnum> = args
    .iter()
    .filter_map(|arg| actual_node_typ(db, arg.clone()).value(db).typ.clone())
    .collect();

  let (trimmed_offset, trimmed_len) = callee.node.trimmed_range();
  let call_result = callee_typ.call_typ(db, arg_typs);
  for kind in call_result.diagnostics {
    diagnostics.push(kind.into_error(trimmed_offset, trimmed_offset + trimmed_len));
  }
  let Some(signature) = call_result.signature else {
    diagnostics
      .push(TdDiagnosticKind::NotCallable.into_error(trimmed_offset, trimmed_offset + trimmed_len));
    return diagnostics;
  };
  let lazy_params = signature.value(db).params.clone();
  let params: Vec<TdTypEnum> = lazy_params
    .iter()
    .filter_map(|lazy| lazy.resolve(db))
    .collect();

  if args.len() > params.len() {
    diagnostics.push(
      TdDiagnosticKind::WrongArgCount {
        expected: params.len(),
        got: args.len(),
      }
      .into_error(trimmed_offset, trimmed_offset + trimmed_len),
    );
    return diagnostics;
  }

  // Typecheck provided args
  for (param, arg_node) in params.iter().zip(args.iter()) {
    let arg_result = actual_node_typ(db, arg_node.clone());
    diagnostics.extend(arg_result.value(db).diagnostics.iter().cloned());
    if let Some(arg_typ) = arg_result.value(db).typ.clone()
      && !is_subtyp_of(db, &arg_typ, param)
    {
      let (trimmed_offset, trimmed_len) = arg_node.node.trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::ArgTypMismatch {
          expected: param.display_name(db),
        }
        .into_error(trimmed_offset, trimmed_offset + trimmed_len),
      );
    }
  }

  // Omitted trailing params are treated as null - check they all accept null
  let null_typ: TdTypEnum = get_null_typ(db).into();
  let has_non_nullable_omitted = params
    .iter()
    .skip(args.len())
    .any(|param| !is_subtyp_of(db, &null_typ, param));
  if has_non_nullable_omitted {
    diagnostics.push(
      TdDiagnosticKind::WrongArgCount {
        expected: params.len(),
        got: args.len(),
      }
      .into_error(trimmed_offset, trimmed_offset + trimmed_len),
    );
    return diagnostics;
  }

  diagnostics
}

fn check_index(
  db: &TypedownDatabase,
  expr: ProjectRedNode,
  indices: Vec<ProjectRedNode>,
) -> Vec<TdDiagnostic> {
  let mut diagnostics = vec![];

  let expr_result = actual_node_typ(db, expr.clone());
  diagnostics.extend(expr_result.value(db).diagnostics.iter().cloned());

  let expr_typ = match expr_result.value(db).typ.clone() {
    Some(typ) => typ,
    None => return diagnostics,
  };

  // Unwrap literal types to their underlying type
  let expr_type = match &expr_typ {
    TdTypEnum::TdLitTyp(lit) => lit.underlying_typ(db),
    _ => expr_typ,
  };

  // If the base expr resolves to a type constructor (e.g. `list` in `list[string]`), use the generic type's arity instead of the metatype (TdTypTyp has arity 0)
  let expr_typ = if expr_type.arity(db) == 0
    && IdentLit::cast(expr.node.clone()).is_some()
    && let Some(symbol) = referee(db, expr.clone()).value(db).value
    && let Some(generic_typ) = evaluate_typ(db, symbol).value(db).typ.clone()
    && generic_typ.arity(db) > 0
  {
    generic_typ
  } else {
    expr_type
  };

  // Type instantiation: no checking is needed because we do not support type bound, only check arity
  if expr_typ.arity(db) > 0 {
    return diagnostics;
  }

  // List element access: index must be a number
  if expr_typ.is_td_list_typ() {
    for index_node in &indices {
      let index_result = actual_node_typ(db, index_node.clone());
      diagnostics.extend(index_result.value(db).diagnostics.iter().cloned());
      if let Some(index_typ) = index_result.value(db).typ.clone() {
        let number_typ = get_number_typ(db);
        if !is_subtyp_of(db, &index_typ, &number_typ.into()) {
          let (trimmed_offset, trimmed_len) = index_node.node.trimmed_range();
          diagnostics.push(
            TdDiagnosticKind::IndexTypMismatch {
              expected: "number".to_string(),
            }
            .into_error(trimmed_offset, trimmed_offset + trimmed_len),
          );
        }
      }
    }
    return diagnostics;
  }

  // Dict element access: index must match key type
  if let TdTypEnum::TdDictTyp(dict) = &expr_typ {
    if let Some(key_typ) = dict
      .value(db)
      .key_typ
      .as_ref()
      .and_then(|lazy_typ| lazy_typ.resolve(db))
    {
      for index_node in &indices {
        let index_result = actual_node_typ(db, index_node.clone());
        diagnostics.extend(index_result.value(db).diagnostics.iter().cloned());
        if let Some(index_typ) = index_result.value(db).typ.clone()
          && !is_subtyp_of(db, &index_typ, &key_typ)
        {
          let (trimmed_offset, trimmed_len) = index_node.node.trimmed_range();
          diagnostics.push(
            TdDiagnosticKind::IndexTypMismatch {
              expected: key_typ.display_name(db),
            }
            .into_error(trimmed_offset, trimmed_offset + trimmed_len),
          );
        }
      }
    }
    return diagnostics;
  }

  // String indexing is valid: index must be a number
  if expr_typ.is_td_string_typ() {
    for index_node in &indices {
      let index_result = actual_node_typ(db, index_node.clone());
      diagnostics.extend(index_result.value(db).diagnostics.iter().cloned());
      if let Some(index_typ) = index_result.value(db).typ.clone() {
        let number_typ = get_number_typ(db);
        if !is_subtyp_of(db, &index_typ, &number_typ.into()) {
          let (trimmed_offset, trimmed_len) = index_node.node.trimmed_range();
          diagnostics.push(
            TdDiagnosticKind::IndexTypMismatch {
              expected: "number".to_string(),
            }
            .into_error(trimmed_offset, trimmed_offset + trimmed_len),
          );
        }
      }
    }
    return diagnostics;
  }

  // Not indexable
  let (trimmed_offset, trimmed_len) = expr.node.trimmed_range();
  diagnostics
    .push(TdDiagnosticKind::NotIndexable.into_error(trimmed_offset, trimmed_offset + trimmed_len));

  diagnostics
}

fn check_prefix(
  db: &TypedownDatabase,
  op: YamlOpKind,
  operand: ProjectRedNode,
) -> Vec<TdDiagnostic> {
  let mut diagnostics = vec![];

  let typecheck_result = typecheck(db, operand.clone());
  diagnostics.extend(typecheck_result.value(db).diagnostics.iter().cloned());

  let operand_result = actual_node_typ(db, operand.clone());
  let operand_typ = match operand_result.value(db).typ.clone() {
    Some(typ) => typ,
    None => return diagnostics,
  };

  let expected_typ: TdTypEnum = match op {
    YamlOpKind::Minus | YamlOpKind::Plus => get_number_typ(db).into(),
    // ~ is logical not: accepts any type (only null and false are falsy)
    YamlOpKind::Tilde => return diagnostics,
    _ => return diagnostics,
  };

  if !is_subtyp_of(db, &operand_typ, &expected_typ) {
    let (trimmed_offset, trimmed_len) = operand.node.trimmed_range();
    diagnostics.push(
      TdDiagnosticKind::OperandTypMismatch {
        op: op.as_str().to_string(),
        expected: expected_typ.display_name(db),
      }
      .into_error(trimmed_offset, trimmed_offset + trimmed_len),
    );
  }

  diagnostics
}

fn check_postfix(db: &TypedownDatabase, op: &str, operand: ProjectRedNode) -> Vec<TdDiagnostic> {
  let mut diagnostics = vec![];
  let typecheck_result = typecheck(db, operand.clone());
  diagnostics.extend(typecheck_result.value(db).diagnostics.iter().cloned());

  if op == "?" {
    let operand_result = actual_node_typ(db, operand.clone());
    if let Some(operand_typ) = operand_result.value(db).typ.clone()
      && !operand_typ.is_typ(db)
    {
      let (trimmed_offset, trimmed_len) = operand.node.trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::OperandTypMismatch {
          op: "?".to_string(),
          expected: "type".to_string(),
        }
        .into_error(trimmed_offset, trimmed_offset + trimmed_len),
      );
    }
  }

  diagnostics
}

fn check_binary(
  db: &TypedownDatabase,
  op: YamlOpKind,
  left: ProjectRedNode,
  right: ProjectRedNode,
) -> Vec<TdDiagnostic> {
  let mut diagnostics = vec![];

  let typecheck_left = typecheck(db, left.clone());
  diagnostics.extend(typecheck_left.value(db).diagnostics.iter().cloned());
  let typecheck_right = typecheck(db, right.clone());
  diagnostics.extend(typecheck_right.value(db).diagnostics.iter().cloned());

  let left_typ_result = actual_node_typ(db, left.clone()).value(db).typ.clone();
  let right_typ_result = actual_node_typ(db, right.clone()).value(db).typ.clone();

  let op_str = op.as_str();

  match op {
    // Arithmetic: both operands must be number
    YamlOpKind::Plus
    | YamlOpKind::Minus
    | YamlOpKind::Mul
    | YamlOpKind::Div
    | YamlOpKind::Mod
    | YamlOpKind::Pow => {
      let number_typ: TdTypEnum = get_number_typ(db).into();
      if let Some(left_typ) = &left_typ_result
        && !is_subtyp_of(db, left_typ, &number_typ)
      {
        let (trimmed_offset, trimmed_len) = left.node.trimmed_range();
        diagnostics.push(
          TdDiagnosticKind::OperandTypMismatch {
            op: op_str.to_string(),
            expected: "number".to_string(),
          }
          .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        );
      }
      if let Some(right_typ) = &right_typ_result
        && !is_subtyp_of(db, right_typ, &number_typ)
      {
        let (trimmed_offset, trimmed_len) = right.node.trimmed_range();
        diagnostics.push(
          TdDiagnosticKind::OperandTypMismatch {
            op: op_str.to_string(),
            expected: "number".to_string(),
          }
          .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        );
      }
    }
    // Logical: both operands must be boolean
    YamlOpKind::And | YamlOpKind::Or => {
      let bool_typ: TdTypEnum = get_bool_typ(db).into();
      if let Some(left_typ) = &left_typ_result
        && !is_subtyp_of(db, left_typ, &bool_typ)
      {
        let (trimmed_offset, trimmed_len) = left.node.trimmed_range();
        diagnostics.push(
          TdDiagnosticKind::OperandTypMismatch {
            op: op_str.to_string(),
            expected: "boolean".to_string(),
          }
          .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        );
      }
      if let Some(right_typ) = &right_typ_result
        && !is_subtyp_of(db, right_typ, &bool_typ)
      {
        let (trimmed_offset, trimmed_len) = right.node.trimmed_range();
        diagnostics.push(
          TdDiagnosticKind::OperandTypMismatch {
            op: op_str.to_string(),
            expected: "boolean".to_string(),
          }
          .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        );
      }
    }
    // Comparison: any type can be compared
    _ => {}
  }

  diagnostics
}

fn check_sequence<'db>(
  db: &'db TypedownDatabase,
  declared_typ: &TdTypEnum<'db>,
  items: Vec<ProjectRedNode>,
) -> Vec<TdDiagnostic> {
  let mut diagnostics = vec![];

  // Get the element type from the list type
  let Some(list) = declared_typ.as_td_list_typ() else {
    return diagnostics;
  };

  let element_typ = match list.element(db).and_then(|element| element.resolve(db)) {
    Some(typ) => typ,
    // Uninstantiated list: no element type constraint
    None => return diagnostics,
  };

  for item in items {
    // Recursively typecheck each item
    let typcheck_result = typecheck(db, item.clone());
    diagnostics.extend(typcheck_result.value(db).diagnostics.iter().cloned());

    // Check item type against element type
    let item_result = actual_node_typ(db, item.clone());
    if let Some(item_typ) = item_result.value(db).typ.clone()
      && !is_subtyp_of(db, &item_typ, &element_typ)
    {
      let (trimmed_offset, trimmed_len) = item.node.trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::ElementTypMismatch {
          expected: element_typ.display_name(db),
        }
        .into_error(trimmed_offset, trimmed_offset + trimmed_len),
      );
    }
  }

  diagnostics
}

#[cfg(test)]
mod tests;
