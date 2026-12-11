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

#[query_derived(TypedownDatabase)]
pub struct SchemaCheckResult<'db> {
  diagnostics: Vec<TdDiagnostic>,
}

/// Check all files in _types for duplicate schema names
#[query_derived(TypedownDatabase)]
pub fn check_schemas<'db>(db: &'db TypedownDatabase, project: Project) -> SchemaCheckResult<'db> {
  let config = get_vault_config(db, project);
  let root_dir = config.value(db).root_dir.clone();
  let project_files = project.value(db).files.clone();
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
mod tests;
