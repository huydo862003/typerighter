//! Typecheck pipeline helpers for tests

use std::collections::HashMap;
use std::path::PathBuf;

use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::actual_node_typ::actual_node_typ;
use crate::db::derived::typechecker::expected_node_typ::expected_node_typ;
use crate::db::derived::typechecker::typecheck::typecheck;
use crate::db::types::{File, FileHandle, FileMetadata, Project, ProjectRedNode, TypResult};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

// Typecheck a fixture file, returning formatted diagnostic codes and messages
pub fn typecheck_file(caller_file: &str, subdir: &str, file: &str) -> String {
  let (db, project, td_file) = load_local_vault(caller_file, subdir, file);
  let root_node = parse_file(&db, project, td_file)
    .get()
    .value(&db)
    .ast
    .clone();
  let result = typecheck(&db, root_node).get();
  format_diagnostics(&result.value(&db).diagnostics, None)
}

// --- actual_node_typ helpers ---

// Path to the evaluate_schema fixture vault
fn vault_root() -> PathBuf {
  std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("src/db/derived/typechecker/actual_node_typ/tests/fixtures/evaluate_schema")
}

fn get_result_typ<'a>(db: &'a TypedownDatabase, project: Project, file: File) -> TypResult<'a> {
  let root_node = parse_file(db, project, file).get().value(db).ast.clone();
  let entries = root_node.mapping_entries().expect("should have entries");
  let result_node = entries
    .into_iter()
    .find(|(key, _)| key == "result")
    .map(|(_, value)| value)
    .expect("should have result field");
  actual_node_typ(db, result_node).get()
}

fn get_actual_field_typ<'a>(
  db: &'a TypedownDatabase,
  project: Project,
  file: File,
  field: &str,
) -> TypResult<'a> {
  let root_node = parse_file(db, project, file).get().value(db).ast.clone();
  let entries = root_node.mapping_entries().expect("should have entries");
  let field_node = entries
    .into_iter()
    .find(|(key, _)| key == field)
    .map(|(_, value)| value)
    .unwrap_or_else(|| panic!("should have field '{field}'"));
  actual_node_typ(db, field_node).get()
}

fn get_actual_root_typ<'a>(
  db: &'a TypedownDatabase,
  project: Project,
  file: File,
) -> TypResult<'a> {
  let root_node = parse_file(db, project, file).get().value(db).ast.clone();
  actual_node_typ(db, root_node).get()
}

// Infer and format the "result" field type and diagnostics for a vault fixture file
pub fn infer_result_typ(caller_file: &str, subdir: &str, file: &str) -> String {
  let (db, project, td_file) = load_local_vault(caller_file, subdir, file);
  let result = get_result_typ(&db, project, td_file);
  format_typ_result(&db, &result)
}

// Infer and format a named field's type and diagnostics for a vault fixture file
pub fn infer_field_typ(caller_file: &str, subdir: &str, file: &str, field: &str) -> String {
  let (db, project, td_file) = load_local_vault(caller_file, subdir, file);
  let result = get_actual_field_typ(&db, project, td_file, field);
  format_typ_result(&db, &result)
}

// Infer and format the root node type and diagnostics for a vault fixture file
pub fn infer_root_typ(caller_file: &str, subdir: &str, file: &str) -> String {
  let (db, project, td_file) = load_local_vault(caller_file, subdir, file);
  let result = get_actual_root_typ(&db, project, td_file);
  format_typ_result(&db, &result)
}

// Infer and format the root node type and diagnostics for a schema file under vault_root()
pub fn infer_schema_root_typ(relative_file: &str) -> String {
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
  let root_node = parse_file(&db, project, file).get().value(&db).ast.clone();
  let result = actual_node_typ(&db, root_node).get();
  format_typ_result(&db, &result)
}

// --- expected_node_typ helpers ---

fn get_mapping_field_node(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  field: &str,
) -> Option<ProjectRedNode> {
  let root = parse_file(db, project, file).get().value(db).ast.clone();
  root
    .mapping_entries()?
    .into_iter()
    .find(|(key, _)| key == field)
    .map(|(_, value)| value)
}

pub fn get_nested_field_node(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  fields: &[&str],
) -> Option<ProjectRedNode> {
  let root = parse_file(db, project, file).get().value(db).ast.clone();
  let mut current = root;
  for field in fields {
    let entries = current.mapping_entries()?;
    current = entries
      .into_iter()
      .find(|(key, _)| key == field)
      .map(|(_, value)| value)?;
  }
  Some(current)
}

pub fn get_sequence_item_node(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  field: &str,
  index: usize,
) -> Option<ProjectRedNode> {
  let field_node = get_mapping_field_node(db, project, file, field)?;
  field_node.sequence_items()?.into_iter().nth(index)
}

// Compute expected_node_typ for a top-level field and format as a snapshot string
pub fn expect_field_typ(caller_file: &str, subdir: &str, file: &str, field: &str) -> String {
  let (db, project, td_file) = load_local_vault(caller_file, subdir, file);
  let field_node = get_mapping_field_node(&db, project, td_file, field)
    .unwrap_or_else(|| panic!("{file} should have field '{field}'"));
  let result = expected_node_typ(&db, field_node).get();
  format_typ_result(&db, &result)
}

// Evaluate the subtype relationship between two schema files in both directions
pub fn render_subtype_relation(
  caller_file: &str,
  subdir: &str,
  child_file: &str,
  parent_file: &str,
) -> String {
  use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
  use crate::db::derived::name_resolver::file_symbol::file_symbol;
  use crate::db::types::derived::obj_system::TdStaticTyp;
  use crate::db::types::typecheck::is_subtyp_of;

  let (db, project, child) = load_local_vault(caller_file, subdir, child_file);
  let parent_suffix = parent_file.rsplit('/').next().unwrap_or(parent_file);
  let parent = project
    .value(&db)
    .files
    .iter()
    .find(|(path, _)| path.ends_with(parent_suffix))
    .map(|(_, file)| *file)
    .unwrap_or_else(|| panic!("parent file '{parent_file}' not found in vault"));
  let child_symbol = file_symbol(&db, project, child)
    .get()
    .value(&db)
    .value
    .unwrap();
  let parent_symbol = file_symbol(&db, project, parent)
    .get()
    .value(&db)
    .value
    .unwrap();
  let child_typ = evaluate_typ(&db, child_symbol)
    .get()
    .value(&db)
    .typ
    .as_ref()
    .unwrap();
  let parent_typ = evaluate_typ(&db, parent_symbol)
    .get()
    .value(&db)
    .typ
    .as_ref()
    .unwrap();
  let child_name = child_typ.display_name(&db);
  let parent_name = parent_typ.display_name(&db);
  let child_sub_parent = is_subtyp_of(&db, child_typ, parent_typ);
  let parent_sub_child = is_subtyp_of(&db, parent_typ, child_typ);
  format!(
    "{child_name} <: {parent_name} = {child_sub_parent}\n{parent_name} <: {child_name} = {parent_sub_child}"
  )
}
