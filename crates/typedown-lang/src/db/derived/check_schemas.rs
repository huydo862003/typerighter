//! Check that schema files have unique names across the _types directory

use std::collections::BTreeMap;
use std::path::PathBuf;

use typedown_incremental::query_derived;
use typedown_types::path::normalize_path;

use crate::db::TypedownDatabase;
use crate::db::derived::get_vault_config::get_vault_config;
use crate::db::types::Project;
use crate::db::utils::is_typ_file;
use crate::syntax::diagnostic::*;
use typedown_incremental::QueryDatabase;

#[query_derived]
pub struct SchemaCheckResult<'db> {
  diagnostics: Vec<TdDiagnostic>,
}

/// Check all files in _types for duplicate schema names
#[query_derived]
pub fn check_schemas<'db>(db: &'db TypedownDatabase, project: Project) -> SchemaCheckResult<'db> {
  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let project_files = project.files(db);
  let mut diagnostics = vec![];
  let mut seen_schemas: BTreeMap<String, PathBuf> = BTreeMap::new();

  let mut schema_paths: Vec<_> = project_files
    .keys()
    .filter(|path| path.starts_with(&root_dir) && is_typ_file(path))
    .collect();
  schema_paths.sort();

  for path in schema_paths {
    let name = path
      .file_stem()
      .and_then(|stem| stem.to_str())
      .unwrap_or_default()
      .to_string();

    let relative_path = path.strip_prefix(&root_dir).unwrap_or(path);
    let normalized_path = normalize_path(relative_path);

    if let Some(existing_path) = seen_schemas.get(&name) {
      let existing_relative = existing_path
        .strip_prefix(&root_dir)
        .unwrap_or(existing_path);
      diagnostics.push(
        TdDiagnosticKind::DuplicateSchemaName {
          name: name.clone(),
          path: normalized_path,
          duplicate_of: normalize_path(existing_relative),
        }
        .into_error(0, 0), // no syntax node available, diagnostic is project-level
      );
    } else {
      seen_schemas.insert(name, path.clone());
    }
  }

  SchemaCheckResult::new(db, diagnostics)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
  use crate::db::derived::name_resolver::file_symbol::file_symbol;
  use crate::db::fixtures::load_vault_fixture;
  use crate::db::types::TdStaticTyp;

  #[test]
  fn check_schemas_allows_nested_schemas_with_unique_names() {
    let (db, project, _) = load_vault_fixture("evaluate/my_vault", "_types/Person.td");
    let result = check_schemas(&db, project);
    assert!(result.diagnostics(&db).is_empty());
  }

  #[test]
  fn evaluate_resource_with_nested_schema_resolves_correctly() {
    let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_nested_schema.td");
    let symbol = file_symbol(&db, project, file).value(&db).unwrap();
    let result = evaluate_resource(&db, symbol);
    assert!(result.diagnostics(&db).is_empty());

    let value = result.value(&db).expect("should evaluate to a value");
    let schema_obj = value.as_td_schema_obj().expect("should be a schema object");
    assert_eq!(schema_obj.schema(&db).display_name(&db), "SpecialPerson");
  }

  #[test]
  fn check_schemas_detects_duplicate_schema_names() {
    let (db, project, _) = load_vault_fixture("evaluate/duplicate_schema_vault", "_types/Item.td");
    let result = check_schemas(&db, project);
    let diagnostics = result.diagnostics(&db);
    assert_eq!(diagnostics.len(), 1);
    assert!(matches!(
      &diagnostics[0],
      TdDiagnostic { kind: TdDiagnosticKind::DuplicateSchemaName { name, path, duplicate_of }, .. }
        if name == "Item" && path == "_types/nested/Item.td" && duplicate_of == "_types/Item.td"
    ));
  }
}
