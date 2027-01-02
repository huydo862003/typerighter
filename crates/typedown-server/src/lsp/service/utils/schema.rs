// Shared schema and link-field utilities for LSP code actions and commands

use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::evaluate::evaluate_typ::evaluate_typ;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::members::members;
use typedown_lang::db::derived::typechecker::get_symbol_typ::get_symbol_typ;
use typedown_lang::db::types::{
  File, Project, PropertyDescriptor, Scope, ScopeKind, SymbolKind, TdStaticTyp, TdTypEnum,
};
use typedown_types::istr::IStr;

// A field is a list if its resolved type (or non-null union member) is a list type
pub fn is_list_field(db: &TypedownDatabase, descriptor: &PropertyDescriptor) -> bool {
  let Some(typ) = descriptor.field_typ.resolve(db) else {
    return false;
  };
  is_list_type(db, &typ)
}

// Check if a type (or a member of a sum type) is a list type
pub fn is_list_type(db: &TypedownDatabase, typ: &TdTypEnum) -> bool {
  match typ {
    TdTypEnum::TdListTyp(_) => true,
    TdTypEnum::TdSumTyp(sum) => sum.value(db).members.iter().any(|member| {
      member
        .resolve(db)
        .is_some_and(|member_typ| matches!(member_typ, TdTypEnum::TdListTyp(_)))
    }),
    _ => false,
  }
}

// Check if a type references a schema by name (handles nullable and list wrappers)
pub fn references_schema(db: &TypedownDatabase, typ: &TdTypEnum, schema_name: &str) -> bool {
  if typ.is_td_schema_typ() && typ.display_name(db) == schema_name {
    return true;
  }
  if let Some(sum) = typ.as_td_sum_typ() {
    return sum.value(db).members.iter().any(|member| {
      member
        .resolve(db)
        .is_some_and(|member_typ| references_schema(db, &member_typ, schema_name))
    });
  }
  if let Some(list) = typ.as_td_list_typ() {
    return list
      .value(db)
      .element_typ
      .as_ref()
      .and_then(|lazy| lazy.resolve(db))
      .is_some_and(|element_typ| references_schema(db, &element_typ, schema_name));
  }
  false
}

// Extract the target schema name from a schema, nullable schema, or list-of-schema type
pub fn extract_schema_name(db: &TypedownDatabase, typ: &TdTypEnum) -> Option<String> {
  if typ.is_td_schema_typ() {
    return Some(typ.display_name(db));
  }
  if let Some(sum) = typ.as_td_sum_typ() {
    for member in &sum.value(db).members {
      if let Some(member_typ) = member.resolve(db)
        && let Some(name) = extract_schema_name(db, &member_typ)
      {
        return Some(name);
      }
    }
  }
  if let Some(list) = typ.as_td_list_typ() {
    return list
      .value(db)
      .element_typ
      .as_ref()
      .and_then(|lazy| lazy.resolve(db))
      .and_then(|element_typ| extract_schema_name(db, &element_typ));
  }
  None
}

// Resolve the schema name declared on a file (via its symbol type)
pub fn get_file_schema_name(db: &TypedownDatabase, project: Project, file: File) -> Option<String> {
  let symbol = file_symbol(db, project, file).value(db).value?;
  let typ = get_symbol_typ(db, symbol).value(db).typ.clone()?;
  typ.as_td_schema_typ().map(|_| typ.display_name(db))
}

// Check if a field on the file's schema is computed
pub fn is_computed_field_on_file(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  field_name: &str,
) -> bool {
  let Some(schema_name) = get_file_schema_name(db, project, file) else {
    return false;
  };
  let scope = Scope::new(db, ScopeKind::Project(project));
  let schema_key = IStr::new(&schema_name);
  let Some(symbol) = members(db, scope)
    .value(db)
    .members
    .get(&schema_key)
    .copied()
  else {
    return false;
  };
  let Some(typ) = evaluate_typ(db, symbol).value(db).typ.clone() else {
    return false;
  };
  let Some(schema) = typ.as_td_schema_typ() else {
    return false;
  };
  let field_key = IStr::new(field_name);
  schema
    .value(db)
    .fields
    .get(&field_key)
    .is_some_and(|descriptor| descriptor.computed_func.is_some())
}

// Find all non-computed (schema_name, field_name) pairs whose field references source_schema
pub fn find_schemas_with_field_typed_as(
  db: &TypedownDatabase,
  project: Project,
  source_schema: &str,
) -> Vec<(String, String)> {
  let scope = Scope::new(db, ScopeKind::Project(project));
  let mut results = Vec::new();

  for (name, symbol) in &members(db, scope).value(db).members {
    if !matches!(symbol.value(db).kind, SymbolKind::UserDefinedSchema(..)) {
      continue;
    }
    let Some(typ) = evaluate_typ(db, *symbol).value(db).typ.clone() else {
      continue;
    };
    let Some(schema) = typ.as_td_schema_typ() else {
      continue;
    };

    for (field_name, descriptor) in &schema.value(db).fields {
      // Computed fields cannot be assigned on instances
      if descriptor.computed_func.is_some() {
        continue;
      }
      let field_references_source = descriptor
        .field_typ
        .resolve(db)
        .is_some_and(|field_typ| references_schema(db, &field_typ, source_schema));
      if field_references_source {
        results.push((name.as_str().to_string(), field_name.to_string()));
      }
    }
  }

  results.sort();
  results
}

// Find all non-computed (field_name, target_schema, is_list) forward-link fields on a file's schema
pub fn find_forward_link_fields(
  db: &TypedownDatabase,
  project: Project,
  file: File,
) -> Vec<(String, String, bool)> {
  let Some(schema_name) = get_file_schema_name(db, project, file) else {
    return vec![];
  };
  let scope = Scope::new(db, ScopeKind::Project(project));
  let schema_key = IStr::new(&schema_name);
  let Some(symbol) = members(db, scope)
    .value(db)
    .members
    .get(&schema_key)
    .copied()
  else {
    return vec![];
  };
  let Some(typ) = evaluate_typ(db, symbol).value(db).typ.clone() else {
    return vec![];
  };
  let Some(schema) = typ.as_td_schema_typ() else {
    return vec![];
  };

  let mut results = Vec::new();
  for (field_name, descriptor) in &schema.value(db).fields {
    if descriptor.computed_func.is_some() {
      continue;
    }
    let Some(field_typ) = descriptor.field_typ.resolve(db) else {
      continue;
    };
    let Some(target_schema) = extract_schema_name(db, &field_typ) else {
      continue;
    };
    let is_list = is_list_type(db, &field_typ);
    results.push((field_name.to_string(), target_schema, is_list));
  }

  results.sort_by(|left, right| left.0.cmp(&right.0));
  results
}

// Convert a filename stem or slug (e.g. "my-cool_file.td") into a readable label ("My cool file")
pub fn convert_file_name_to_label(name: &str) -> String {
  let stem = name.strip_suffix(".td").unwrap_or(name);
  let joined = stem
    .split(['-', '_'])
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" ");
  let mut chars = joined.chars();
  match chars.next() {
    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    None => String::new(),
  }
}

#[cfg(test)]
mod tests {
  use super::convert_file_name_to_label;

  #[test]
  fn convert_file_name_to_label_strips_extension_and_replaces_separators() {
    assert_eq!(
      convert_file_name_to_label("my-cool_file.td"),
      "My cool file"
    );
    assert_eq!(convert_file_name_to_label("simple.td"), "Simple");
    assert_eq!(
      convert_file_name_to_label("already--spaced__out.td"),
      "Already spaced out"
    );
    assert_eq!(convert_file_name_to_label("no-extension"), "No extension");
  }
}
