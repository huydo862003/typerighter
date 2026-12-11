//! expected_node_typ test helpers

use super::super::expected_node_typ;
use crate::db::TypedownDatabase;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{File, Project, ProjectRedNode};
use crate::tests::utils::fixture::load_vault_fixture;
use crate::tests::utils::typ::format_typ_result;

fn get_field_node(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  field: &str,
) -> Option<ProjectRedNode> {
  let root = parse_file(db, project, file).value(db).ast.clone();
  root
    .mapping_entries()?
    .into_iter()
    .find(|(key, _)| key == field)
    .map(|(_, value)| value)
}

fn get_nested_field_node(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  fields: &[&str],
) -> Option<ProjectRedNode> {
  let root = parse_file(db, project, file).value(db).ast.clone();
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

fn get_sequence_item_node(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  field: &str,
  index: usize,
) -> Option<ProjectRedNode> {
  let field_node = get_field_node(db, project, file, field)?;
  field_node.sequence_items()?.into_iter().nth(index)
}

// Compute expected_node_typ for a top-level field and format as a snapshot string
pub(super) fn expect_field_typ(vault: &str, file: &str, field: &str) -> String {
  let (db, project, td_file) = load_vault_fixture(vault, file);
  let field_node = get_field_node(&db, project, td_file, field)
    .unwrap_or_else(|| panic!("{file} should have field '{field}'"));
  let result = expected_node_typ(&db, field_node);
  format_typ_result(&db, &result)
}

// Compute expected_node_typ for a nested field path and format as a snapshot string
pub(super) fn expect_nested_field_typ(vault: &str, file: &str, fields: &[&str]) -> String {
  let (db, project, td_file) = load_vault_fixture(vault, file);
  let field_node = get_nested_field_node(&db, project, td_file, fields)
    .unwrap_or_else(|| panic!("{file} should have nested field path {fields:?}"));
  let result = expected_node_typ(&db, field_node);
  format_typ_result(&db, &result)
}

// Compute expected_node_typ for the root node of a file and format as a snapshot string
pub(super) fn expect_root_typ(vault: &str, file: &str) -> String {
  let (db, project, td_file) = load_vault_fixture(vault, file);
  let root = parse_file(&db, project, td_file).value(&db).ast.clone();
  let result = expected_node_typ(&db, root);
  format_typ_result(&db, &result)
}

// Compute expected_node_typ for a sequence item at index and format as a snapshot string
pub(super) fn expect_sequence_item_typ(
  vault: &str,
  file: &str,
  field: &str,
  index: usize,
) -> String {
  let (db, project, td_file) = load_vault_fixture(vault, file);
  let item_node = get_sequence_item_node(&db, project, td_file, field, index)
    .unwrap_or_else(|| panic!("{file} should have sequence item {field}[{index}]"));
  let result = expected_node_typ(&db, item_node);
  format_typ_result(&db, &result)
}
