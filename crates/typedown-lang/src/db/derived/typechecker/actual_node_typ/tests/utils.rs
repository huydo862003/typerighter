//! actual_node_typ test helpers

pub(super) use super::super::generalize_free_variables;
pub(super) use crate::tests::utils::typ::{format_typ, format_typ_result};

use std::collections::HashMap;
use std::path::PathBuf;

use super::super::actual_node_typ;
use crate::db::derived::get_builtin_typs::get_obj_typ;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{
  Binder, File, FileHandle, FileMetadata, LazyTyp, Project, ProjectRedNode, TdBoundVariableTyp,
  TdFreeVariableTyp, TdStaticTyp, TdTypEnum, TypResult, Variance,
};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::tests::utils::fixture::{get_crate_fixture_path, load_vault_fixture};

// Path to the evaluate_schema fixture vault
fn vault_root() -> PathBuf {
  get_crate_fixture_path(
    "src/db/derived/typechecker/actual_node_typ/tests/fixtures/evaluate_schema",
  )
}

// Create N free/bound variable pairs for generalize_free_variables tests
pub(super) fn create_test_mapping<'db>(
  db: &'db TypedownDatabase,
  site: ProjectRedNode,
  count: usize,
) -> (
  Vec<TdFreeVariableTyp<'db>>,
  Vec<TdBoundVariableTyp<'db>>,
  HashMap<TdFreeVariableTyp<'db>, TdBoundVariableTyp<'db>>,
) {
  let mut free_variables = vec![];
  let mut bound_variables = vec![];
  let mut mapping = HashMap::new();
  for index in 0..count {
    let bound = TdBoundVariableTyp::new(
      db,
      Binder::Closure(site.clone()),
      index,
      LazyTyp::eager(get_obj_typ(db).into()),
      Variance::Covariant,
    );
    let free = TdFreeVariableTyp::new(db, bound, site.clone());
    mapping.insert(free, bound);
    free_variables.push(free);
    bound_variables.push(bound);
  }
  (free_variables, bound_variables, mapping)
}

fn get_result_typ<'a>(db: &'a TypedownDatabase, project: Project, file: File) -> TypResult<'a> {
  let root_node = parse_file(db, project, file).value(db).ast.clone();
  let entries = root_node.mapping_entries().expect("should have entries");
  let result_node = entries
    .into_iter()
    .find(|(key, _)| key == "result")
    .map(|(_, value)| value)
    .expect("should have result field");
  actual_node_typ(db, result_node)
}

fn get_field_typ<'a>(
  db: &'a TypedownDatabase,
  project: Project,
  file: File,
  field: &str,
) -> TypResult<'a> {
  let root_node = parse_file(db, project, file).value(db).ast.clone();
  let entries = root_node.mapping_entries().expect("should have entries");
  let field_node = entries
    .into_iter()
    .find(|(key, _)| key == field)
    .map(|(_, value)| value)
    .unwrap_or_else(|| panic!("should have field '{field}'"));
  actual_node_typ(db, field_node)
}

fn get_root_typ<'a>(db: &'a TypedownDatabase, project: Project, file: File) -> TypResult<'a> {
  let root_node = parse_file(db, project, file).value(db).ast.clone();
  actual_node_typ(db, root_node)
}

// Infer and format the "result" field type and diagnostics for a vault fixture file
pub(super) fn infer_result_typ(vault: &str, file: &str) -> String {
  let (db, project, td_file) = load_vault_fixture(vault, file);
  let result = get_result_typ(&db, project, td_file);
  format_typ_result(&db, &result)
}

// Infer and format a named field's type and diagnostics for a vault fixture file
pub(super) fn infer_field_typ(vault: &str, file: &str, field: &str) -> String {
  let (db, project, td_file) = load_vault_fixture(vault, file);
  let result = get_field_typ(&db, project, td_file, field);
  format_typ_result(&db, &result)
}

// Infer and format the root node type and diagnostics for a vault fixture file
pub(super) fn infer_root_typ(vault: &str, file: &str) -> String {
  let (db, project, td_file) = load_vault_fixture(vault, file);
  let result = get_root_typ(&db, project, td_file);
  format_typ_result(&db, &result)
}

// Infer and format the root node type and diagnostics for a schema file under vault_root()
pub(super) fn infer_schema_root_typ(relative_file: &str) -> String {
  let vault = vault_root();
  let schema_file_path = vault.join(relative_file);
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let file = File::new(
    &mut db,
    FileHandle::Path(schema_file_path.clone(), FileMetadata::default()),
  );
  let files = HashMap::from([(schema_file_path, file)]);
  let project = Project::new(&mut db, vault, files, None);
  let root_node = parse_file(&db, project, file).value(&db).ast.clone();
  let result = actual_node_typ(&db, root_node);
  format_typ_result(&db, &result)
}

// Look up a field type on a resolved type (method/property access)
pub(super) fn get_typ_field_typ<'a>(
  db: &'a TypedownDatabase,
  typ: &TdTypEnum<'a>,
  field: &str,
) -> TdTypEnum<'a> {
  typ
    .lookup_field_typ(db, field)
    .unwrap_or_else(|| panic!("type should have field '{field}'"))
}
