//! Evaluate a schema symbol to extract the type it defines

use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use crate::db::derived::builtin_schemas::node_set::get_node_set_typ;
use crate::syntax::diagnostic::*;
use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::get_builtin_typs::{
  get_bool_typ, get_date_typ, get_datetime_typ, get_dict_typ, get_list_typ, get_lit_typ,
  get_math_typ, get_null_typ, get_number_typ, get_obj_typ, get_schema_meta_typ, get_string_typ,
  get_sum_typ, get_time_typ, get_typ_typ,
};
use crate::db::derived::name_resolver::referee::referee;
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::derived::parse_file::parse_file;
use crate::db::derived::schema_prop::get_schema_prop_typ;
use crate::db::types::typecheck::is_subtyp_of;
use crate::db::types::{
  BuiltinSchemaKind, File, LazyTyp, LitValue, Project, ProjectRedNode, PropertyDescriptor, Symbol,
  SymbolKind, TdBlobTyp, TdObjEnum, TdProductTyp, TdSchemaTyp, TdStaticTyp, TdTypEnum, TypResult,
};
use crate::syntax::ast::{
  AstNode, BinaryExpr, IdentLit, IndexExpr, NumberLit, ParenExpr, PostfixExpr, PrefixExpr,
  StringLit, YamlOpKind,
};
use std::collections::HashSet;
use typedown_types::either::Either;

#[query_derived(TypedownDatabase)]
pub fn evaluate_typ<'db>(db: &'db TypedownDatabase, symbol: Symbol) -> TypResult<'db> {
  let base = evaluate_typ_unvalidated(db, symbol).get();
  let refinement = validate_subtype(db, symbol).get();
  let mut diagnostics = base.value(db).diagnostics.to_vec();
  diagnostics.extend(refinement.value(db).diagnostics.iter().cloned());
  TypResult::new(db, base.value(db).typ.clone(), diagnostics)
}

#[query_derived(TypedownDatabase)]
pub(crate) fn evaluate_typ_unvalidated<'db>(
  db: &'db TypedownDatabase,
  symbol: Symbol,
) -> TypResult<'db> {
  match symbol.value(db).kind {
    SymbolKind::BuiltinSchema(kind) => {
      let typ: TdTypEnum = match kind {
        BuiltinSchemaKind::String => get_string_typ(db).get().into(),
        BuiltinSchemaKind::Number => get_number_typ(db).get().into(),
        BuiltinSchemaKind::Bool => get_bool_typ(db).get().into(),
        BuiltinSchemaKind::Date => get_date_typ(db).get().into(),
        BuiltinSchemaKind::DateTime => get_datetime_typ(db).get().into(),
        BuiltinSchemaKind::Time => get_time_typ(db).get().into(),
        BuiltinSchemaKind::List => get_list_typ(db).get().into(),
        BuiltinSchemaKind::Dict => get_dict_typ(db).get().into(),
        BuiltinSchemaKind::Math => get_math_typ(db).get().into(),
        BuiltinSchemaKind::Schema => get_schema_meta_typ(db).get().into(),
        BuiltinSchemaKind::TypTyp => get_typ_typ(db).get().into(),
        BuiltinSchemaKind::SchemaProperty => get_schema_prop_typ(db).get().into(),
        BuiltinSchemaKind::Obj => get_obj_typ(db).get().into(),
        BuiltinSchemaKind::NodeSet => get_node_set_typ(db).get().into(),
      };
      TypResult::new(db, Some(typ), vec![])
    }
    SymbolKind::UserDefinedSchema(project, file) => {
      evaluate_user_defined_schema(db, symbol.name(db), project, file)
    }
    SymbolKind::Asset(_, _, _) => TypResult::new(db, Some(TdBlobTyp::get(db).into()), vec![]),
    SymbolKind::UserDefinedResource(_, _)
    | SymbolKind::BuiltinMacro(_)
    | SymbolKind::BuiltinGlobal(_) => TypResult::new(db, None, vec![]),
    SymbolKind::FuncParam(_, _, _, _) => TypResult::new(db, None, vec![]),
    SymbolKind::DocumentHeading(_, _, _, _, _)
    | SymbolKind::DocumentReferenceLink(_, _, _, _)
    | SymbolKind::DocumentBlockId(_, _, _, _)
    | SymbolKind::DocumentFootnoteDefinition(_, _, _, _) => TypResult::new(db, None, vec![]),
  }
}

fn evaluate_user_defined_schema<'db>(
  db: &'db TypedownDatabase,
  schema_name: String,
  project: Project,
  file: File,
) -> TypResult<'db> {
  let mut diagnostics = vec![];

  let root_node = parse_file(db, project, file).get().value(db).ast.clone();

  let child_entries = match root_node.mapping_entries() {
    Some(entries) => entries,
    None => return TypResult::new(db, None, diagnostics),
  };

  // Resolve _extends if present
  let (inherited_fields, parent_typ) =
    resolve_parent_schema(db, &schema_name, &child_entries, &mut diagnostics);

  let child_builtins: BTreeMap<IStr, Either<ProjectRedNode, TdObjEnum>> = child_entries
    .iter()
    .filter(|(key, _)| key.starts_with('_'))
    .map(|(key, value)| (IStr::new(key), Either::Left(value.clone())))
    .collect();

  // Find the "properties" entry
  let child_properties_node = child_entries.iter().find(|(key, _)| key == "properties");
  let child_properties_entries = match child_properties_node {
    Some((_, props_node)) => match props_node.mapping_entries() {
      Some(entries) => entries,
      None => {
        let (trimmed_offset, trimmed_len) = props_node.node.trimmed_range();
        diagnostics.push(
          TdDiagnosticKind::FieldTypMismatch {
            field: "properties".to_string(),
            expected: "mapping".to_string(),
          }
          .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        );
        return TypResult::new(db, None, diagnostics);
      }
    },
    None => {
      // No own properties: return with only inherited fields
      return TypResult::new(
        db,
        Some(
          TdSchemaTyp::new(
            db,
            schema_name,
            child_builtins,
            inherited_fields,
            BTreeMap::new(),
            parent_typ,
            None,
          )
          .into(),
        ),
        diagnostics,
      );
    }
  };

  // Start with inherited fields, then overlay own fields
  let mut child_fields = inherited_fields.clone();
  let mut seen_child_props: HashSet<&str> = HashSet::new();

  for (prop_name, prop_node) in &child_properties_entries {
    let (trimmed_offset, trimmed_len) = prop_node.node.trimmed_range();

    if !seen_child_props.insert(prop_name.as_str()) {
      diagnostics.push(
        TdDiagnosticKind::DuplicateKey {
          key: prop_name.clone(),
        }
        .into_error(trimmed_offset, trimmed_offset + trimmed_len),
      );
      continue;
    }
    if let Some(child_descriptor) =
      resolve_property_descriptor(db, prop_node.clone(), &mut diagnostics)
    {
      child_fields.insert(IStr::new(prop_name), child_descriptor);
    }
  }

  TypResult::new(
    db,
    Some(
      TdSchemaTyp::new(
        db,
        schema_name,
        child_builtins,
        child_fields,
        BTreeMap::new(),
        parent_typ,
        None,
      )
      .into(),
    ),
    diagnostics,
  )
}

// Separate from evaluate_typ_unvalidated so the schema is cached before we resolve field types
#[query_derived(TypedownDatabase)]
pub(crate) fn validate_subtype<'db>(db: &'db TypedownDatabase, symbol: Symbol) -> TypResult<'db> {
  let mut diagnostics = vec![];

  let child_typ = match evaluate_typ_unvalidated(db, symbol)
    .get()
    .value(db)
    .typ
    .clone()
  {
    Some(typ) => typ,
    None => return TypResult::new(db, None, diagnostics),
  };
  let schema = match child_typ.as_td_schema_typ() {
    Some(schema) => schema,
    None => return TypResult::new(db, None, diagnostics),
  };
  let parent_typ = match schema.value(db).parent.clone() {
    Some(parent) => parent,
    None => return TypResult::new(db, None, diagnostics),
  };
  let parent_schema = match parent_typ.as_td_schema_typ() {
    Some(schema) => schema,
    None => return TypResult::new(db, None, diagnostics),
  };

  let SymbolKind::UserDefinedSchema(project, file) = symbol.value(db).kind else {
    return TypResult::new(db, None, diagnostics);
  };
  let root_node = parse_file(db, project, file).get().value(db).ast.clone();
  let Some(entries) = root_node.mapping_entries() else {
    return TypResult::new(db, None, diagnostics);
  };
  let Some((_, props_node)) = entries.iter().find(|(key, _)| key == "properties") else {
    return TypResult::new(db, None, diagnostics);
  };
  let Some(prop_entries) = props_node.mapping_entries() else {
    return TypResult::new(db, None, diagnostics);
  };

  let parent_fields = parent_schema.value(db).fields.clone();

  for (prop_name, prop_node) in &prop_entries {
    let (trimmed_offset, trimmed_len) = prop_node.node.trimmed_range();

    let prop_istr = IStr::new(prop_name);
    let Some(parent_descriptor) = parent_fields.get(&prop_istr) else {
      continue;
    };
    let child_fields = schema.value(db).fields.clone();
    let Some(child_descriptor) = child_fields.get(&prop_istr) else {
      continue;
    };

    if let (Some(child_field_typ), Some(parent_field_typ)) = (
      child_descriptor.field_typ.resolve(db),
      parent_descriptor.field_typ.resolve(db),
    ) && !is_subtyp_of(db, &child_field_typ, &parent_field_typ)
    {
      diagnostics.push(
        TdDiagnosticKind::FieldRefinementViolation {
          field: prop_name.clone(),
          parent_schema: parent_schema.value(db).name.clone(),
          expected: parent_field_typ.display_name(db),
          got: child_field_typ.display_name(db),
        }
        .into_error(trimmed_offset, trimmed_offset + trimmed_len),
      );
    }
  }

  TypResult::new(db, Some(child_typ), diagnostics)
}

// Resolve _extends parent, pre-walking to detect cycles
fn resolve_parent_schema<'db>(
  db: &'db TypedownDatabase,
  child_name: &str,
  child_entries: &[(String, ProjectRedNode)],
  diagnostics: &mut Vec<TdDiagnostic>,
) -> (
  BTreeMap<IStr, PropertyDescriptor<'db>>, // Inherited fields
  Option<TdTypEnum<'db>>,                  // The parent schema
) {
  let Some((_, extends_node)) = child_entries.iter().find(|(key, _)| key == "_extends") else {
    return (BTreeMap::new(), None);
  };

  let resolved_parent_symbol_result = referee(db, extends_node.clone()).get();
  let Some(parent_symbol) = resolved_parent_symbol_result.value(db).value else {
    let red_node = &extends_node.node;
    let (trimmed_offset, trimmed_len) = red_node.trimmed_range();
    diagnostics.push(
      TdDiagnosticKind::UnresolvedExtends {
        name: red_node.text(),
      }
      .into_error(trimmed_offset, trimmed_offset + trimmed_len),
    );
    return (BTreeMap::new(), None);
  };

  if !matches!(
    parent_symbol.value(db).kind,
    SymbolKind::UserDefinedSchema(..)
  ) {
    let red_node = &extends_node.node;
    let (trimmed_offset, trimmed_len) = red_node.trimmed_range();
    diagnostics.push(
      TdDiagnosticKind::UnresolvedExtends {
        name: red_node.text(),
      }
      .into_error(trimmed_offset, trimmed_offset + trimmed_len),
    );
    return (BTreeMap::new(), None);
  }

  // Pre-walk the _extends chain to detect cycles before calling evaluate_typ
  if let Some(cycle) = detect_extends_cycle(db, child_name, parent_symbol) {
    let red_node = &extends_node.node;
    let (trimmed_offset, trimmed_len) = red_node.trimmed_range();
    diagnostics.push(
      TdDiagnosticKind::CircularExtension {
        name: child_name.to_string(),
        cycle,
      }
      .into_error(trimmed_offset, trimmed_offset + trimmed_len),
    );
    return (BTreeMap::new(), None);
  }

  let parent_result = evaluate_typ(db, parent_symbol).get();
  diagnostics.extend(parent_result.value(db).diagnostics.iter().cloned());

  let Some(parent_typ) = parent_result.value(db).typ.clone() else {
    return (BTreeMap::new(), None);
  };

  let Some(parent_schema) = parent_typ.as_td_schema_typ() else {
    return (BTreeMap::new(), None);
  };

  (parent_schema.value(db).fields.clone(), Some(parent_typ))
}

// Walk _extends by reading raw AST to detect cycles without triggering evaluate_typ
fn detect_extends_cycle(
  db: &TypedownDatabase,
  start_name: &str,
  mut current_symbol: Symbol,
) -> Option<Vec<String>> {
  let mut visited = HashSet::new();
  visited.insert(start_name.to_string());

  loop {
    let name = current_symbol.name(db);
    if visited.contains(&name) {
      let mut cycle: Vec<String> = visited.into_iter().collect();
      cycle.sort();
      cycle.push(name);
      return Some(cycle);
    }
    visited.insert(name);

    let SymbolKind::UserDefinedSchema(project, file) = current_symbol.value(db).kind else {
      return None;
    };

    let root_node = parse_file(db, project, file).get().value(db).ast.clone();
    let entries = root_node.mapping_entries()?;
    let (_, extends_node) = entries.iter().find(|(key, _)| key == "_extends")?;

    let resolved = referee(db, extends_node.clone()).get();
    let next_symbol = resolved.value(db).value?;
    if !matches!(
      next_symbol.value(db).kind,
      SymbolKind::UserDefinedSchema(..)
    ) {
      return None;
    }
    current_symbol = next_symbol;
  }
}

// Process a property descriptor like `{ type: string, default: "hello" }`
pub(crate) fn resolve_property_descriptor<'db>(
  db: &'db TypedownDatabase,
  project_node: ProjectRedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<PropertyDescriptor<'db>> {
  let entries = project_node.mapping_entries()?;

  let mut field_typ: Option<LazyTyp> = None;
  let mut default_value: Option<ProjectRedNode> = None;
  let mut computed_func_value: Option<ProjectRedNode> = None;

  for (key, value_node) in &entries {
    match key.as_str() {
      "type" => {
        field_typ = resolve_typ_lazy(db, value_node.clone(), diagnostics);
      }
      "default" => {
        default_value = Some(value_node.clone());
      }
      "computed" => {
        computed_func_value = Some(value_node.clone());
      }
      _ => {}
    }
  }

  if default_value.is_some()
    && let Some(ref computed_node) = computed_func_value
  {
    let (trimmed_offset, trimmed_len) = computed_node.node.trimmed_range();
    diagnostics.push(
      TdDiagnosticKind::FieldTypMismatch {
        field: "computed".to_string(),
        expected: "property cannot specify both default and computed".to_string(),
      }
      .into_error(trimmed_offset, trimmed_offset + trimmed_len),
    );
    return None;
  }

  let default_obj = default_value.and_then(|definition_node| {
    let file_scope =
      get_file_runtime_scope(db, definition_node.project, definition_node.file).get();
    evaluate_node(db, definition_node, file_scope)
      .get()
      .value(db)
      .value
      .clone()
  });

  let computed_func = computed_func_value.map(Either::<ProjectRedNode, TdObjEnum>::Left);

  if field_typ.is_none()
    && let Some(Either::Right(ref computed_obj)) = computed_func
    && let Some(func_obj) = computed_obj.as_td_func_obj()
  {
    field_typ = Some(func_obj.value(db).signature.value(db).ret.clone());
  }

  field_typ.map(|lazy| PropertyDescriptor {
    field_typ: lazy,
    default_value: default_obj,
    computed_func,
  })
}

pub(crate) fn resolve_typ_lazy<'db>(
  db: &'db TypedownDatabase,
  project_node: ProjectRedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
) -> Option<LazyTyp<'db>> {
  let node = project_node.node.clone();
  let project = project_node.project;
  let file = project_node.file;

  // BinaryExpr: handles `|` (union)
  if let Some(binary) = BinaryExpr::cast(node.clone()) {
    let op = binary.op().and_then(|op| op.kind());
    if let Some(YamlOpKind::Pipe) = op {
      // Desugar A | B to Sum([A, B])
      let left_expr = binary.left()?;
      let right_expr = binary.right()?;
      let left_node = ProjectRedNode::new(project, file, left_expr.syntax().clone());
      let right_node = ProjectRedNode::new(project, file, right_expr.syntax().clone());
      let left = resolve_typ_lazy(db, left_node, diagnostics)?;
      let right = resolve_typ_lazy(db, right_node, diagnostics)?;
      return Some(LazyTyp::eager(
        get_sum_typ(db, vec![left, right]).get().into(),
      ));
    }
  }

  // PostfixExpr: T? -> Sum([T, null])
  if let Some(postfix) = PostfixExpr::cast(node.clone()) {
    let op_text = postfix
      .op()
      .map(|op| op.syntax().text())
      .unwrap_or_default();
    if op_text == "?" {
      let operand_expr = postfix.expr()?;
      let operand_node = ProjectRedNode::new(project, file, operand_expr.syntax().clone());
      let inner = resolve_typ_lazy(db, operand_node, diagnostics)?;
      let null_lazy = LazyTyp::eager(get_null_typ(db).get().into());
      return Some(LazyTyp::eager(
        get_sum_typ(db, vec![inner, null_lazy]).get().into(),
      ));
    }
  }

  // IdentLit: simple type reference like `type: string`
  // Also covers YAML null/bool special values
  if let Some(ident) = IdentLit::cast(node.clone()) {
    match ident.value().as_deref() {
      Some("null") => return Some(LazyTyp::eager(get_null_typ(db).get().into())),
      Some("true") => {
        return Some(LazyTyp::eager(
          get_lit_typ(db, LitValue::Bool(true)).get().into(),
        ));
      }
      Some("false") => {
        return Some(LazyTyp::eager(
          get_lit_typ(db, LitValue::Bool(false)).get().into(),
        ));
      }
      _ => {}
    }
    let resolved = referee(db, project_node).get();
    return match resolved.value(db).value {
      Some(symbol) => match symbol.value(db).kind.clone() {
        SymbolKind::UserDefinedSchema(_, _) => Some(LazyTyp::lazy(symbol)),
        _ => {
          let result = evaluate_typ(db, symbol).get();
          diagnostics.extend(result.value(db).diagnostics.iter().cloned());
          result.value(db).typ.clone().map(LazyTyp::eager)
        }
      },
      None => {
        let (trimmed_offset, trimmed_len) = node.trimmed_range();
        diagnostics.push(
          TdDiagnosticKind::UnresolvedSchema { name: node.text() }
            .into_error(trimmed_offset, trimmed_offset + trimmed_len),
        );
        None
      }
    };
  }

  // StrLit: lit type like `type: "draft"`
  if let Some(string_lit) = StringLit::cast(node.clone())
    && !string_lit.is_interpolated()
  {
    let value: String = string_lit
      .fragments()
      .filter_map(|fragment| match fragment {
        Either::Left(string) => Some(string),
        _ => None,
      })
      .collect::<Vec<_>>()
      .concat();
    return Some(LazyTyp::eager(
      get_lit_typ(db, LitValue::String(value)).get().into(),
    ));
  }

  // NumberLit: lit type like `type: 42`
  if let Some(number) = NumberLit::cast(node.clone()) {
    let value = number
      .value()
      .map(|value| value.to_string())
      .unwrap_or_default();
    return Some(LazyTyp::eager(
      get_lit_typ(db, LitValue::Number(value)).get().into(),
    ));
  }

  // YamlSequence/ListLit: union type like `[string, number]`
  if let Some(items) = project_node.sequence_items() {
    let mut members = vec![];
    for item in items {
      if let Some(lazy) = resolve_typ_lazy(db, item, diagnostics) {
        members.push(lazy);
      }
    }
    return if members.is_empty() {
      None
    } else {
      Some(LazyTyp::eager(
        get_sum_typ(db, members.into_iter().collect()).get().into(),
      ))
    };
  }

  // Dicts: `type: { name: { type: string }, age: { type: number } }`
  if let Some(entries) = project_node.mapping_entries() {
    let mut fields = BTreeMap::new();
    for (key, value_node) in entries {
      if let Some(descriptor) = resolve_property_descriptor(db, value_node, diagnostics) {
        fields.insert(IStr::new(&key), descriptor.field_typ);
      }
    }
    return Some(LazyTyp::eager(TdProductTyp::new(db, None, fields).into()));
  }

  // IndexExpr: generic type instantiation like `type: list[string]`
  if let Some(index_expr) = IndexExpr::cast(node.clone()) {
    let base_expr = index_expr.expr()?;
    let base_node = ProjectRedNode::new(project, file, base_expr.syntax().clone());
    let base = resolve_typ_lazy(db, base_node, diagnostics)?;
    let base_typ = base.resolve(db)?;
    if base_typ.arity(db) == 0 {
      return Some(LazyTyp::eager(base_typ));
    }
    let mut arg_typs = vec![];
    for index_expr_item in index_expr.indices() {
      let index_node = ProjectRedNode::new(project, file, index_expr_item.syntax().clone());
      arg_typs.push(resolve_typ_lazy(db, index_node, diagnostics)?);
    }
    let instantiate_result = base_typ.instantiate(db, arg_typs);
    diagnostics.extend(instantiate_result.value(db).diagnostics.iter().cloned());
    return Some(LazyTyp::eager(instantiate_result.value(db).typ.clone()));
  }

  // Parenthesized expression: `(a + b)`
  let node = match ParenExpr::cast_or_recover(node) {
    Either::Left(paren) => {
      if let Some(inner_expr) = paren.expr() {
        let inner_node = ProjectRedNode::new(project, file, inner_expr.syntax().clone());
        return resolve_typ_lazy(db, inner_node, diagnostics);
      }
      paren.syntax().clone()
    }
    Either::Right(node) => node,
  };

  // PrefixExpr with Tag op: `!type expr`
  let node = match PrefixExpr::cast_or_recover(node) {
    Either::Left(prefix) => {
      if let Some(op) = prefix.op()
        && let Some(YamlOpKind::Tag(ref tag_name)) = op.kind()
        && tag_name == "type"
        && let Some(inner_expr) = prefix.expr()
      {
        let inner_node = ProjectRedNode::new(project, file, inner_expr.syntax().clone());
        return resolve_typ_lazy(db, inner_node, diagnostics);
      }
      prefix.syntax().clone()
    }
    Either::Right(node) => node,
  };

  let (trimmed_offset, trimmed_len) = node.trimmed_range();
  diagnostics.push(
    TdDiagnosticKind::FieldTypMismatch {
      field: "type".to_string(),
      expected: "type expression".to_string(),
    }
    .into_error(trimmed_offset, trimmed_offset + trimmed_len),
  );
  None
}

#[cfg(test)]
mod tests;
