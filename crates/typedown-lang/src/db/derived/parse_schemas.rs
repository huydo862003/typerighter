//! Tracked query to parse all schema files in the vault's _types directory

use std::collections::BTreeMap;

use typedown_incremental::query_derived;
use typedown_incremental::tasks::iter::{IntoParallelIterator, ParallelIterator};

use crate::db::TypedownDatabase;
use crate::db::types::{Project, SchemaAstResults};
use crate::db::utils::is_typ_file;

use super::get_vault_config::get_vault_config;
use super::parse_file::parse_file;

#[query_derived(TypedownDatabase)]
pub fn parse_schemas<'db>(db: &'db TypedownDatabase, project: Project) -> SchemaAstResults<'db> {
  let config = get_vault_config(db, project).get();
  let config_value = config.value(db);
  let root_dir = &config_value.root_dir;
  let project_value = project.value(db);
  let project_files = &project_value.files;

  let typ_files: Vec<_> = project_files
    .iter()
    .filter(|(path, _)| path.starts_with(root_dir) && is_typ_file(path))
    .map(|(path, file)| (path.clone(), *file))
    .collect();

  let schema_asts: BTreeMap<_, _> = typ_files
    .into_par_iter()
    .map(|(path, file)| {
      let ast = parse_file(db, project, file).spawn_task();
      (path, ast)
    })
    .collect();

  SchemaAstResults::new(db, schema_asts)
}
