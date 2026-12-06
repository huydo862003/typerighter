mod fields;
mod nested_and_unions;

use crate::db::{
  TypedownDatabase,
  derived::parse_file::parse_file,
  types::{File, Project, ProjectRedNode},
};

pub(super) fn get_field_node(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  field: &str,
) -> Option<ProjectRedNode> {
  let root = parse_file(db, project, file).ast(db);
  root
    .mapping_entries()?
    .into_iter()
    .find(|(key, _)| key == field)
    .map(|(_, value)| value)
}

/// Get the node for a nested field value: top[field1][field2]
pub(super) fn get_nested_field_node(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  fields: &[&str],
) -> Option<ProjectRedNode> {
  let root = parse_file(db, project, file).ast(db);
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
