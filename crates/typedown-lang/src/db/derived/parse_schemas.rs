//! Tracked query to parse all schema files in the vault's _types directory

use std::collections::BTreeMap;

use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use crate::db::types::{Project, SchemaAstResults};
use crate::db::utils::is_typ_file;

use super::get_vault_config::get_vault_config;
use super::parse_file::parse_file;

#[query_derived(TypedownDatabase)]
pub fn parse_schemas<'db>(db: &'db TypedownDatabase, project: Project) -> SchemaAstResults<'db> {
  let config = get_vault_config(db, project);
  let config_value = config.value(db);
  let root_dir = &config_value.root_dir;
  let project_value = project.value(db);
  let project_files = &project_value.files;

  let mut schema_asts = BTreeMap::new();

  for (path, file) in project_files {
    if path.starts_with(root_dir) && is_typ_file(path) {
      let ast = parse_file(db, project, *file);
      schema_asts.insert(path.clone(), ast);
    }
  }

  SchemaAstResults::new(db, schema_asts)
}
