use crate::db::{
  QueryStorage, TypedownDatabase,
  derived::parse_file::parse_file,
  types::{File, FileHandle, FileMetadata, Project, ProjectRedNode},
};
use std::collections::HashMap;
use std::path::PathBuf;

pub(super) fn make_db() -> TypedownDatabase {
  TypedownDatabase {
    storage: QueryStorage::default(),
  }
}

pub(super) fn make_project(db: &TypedownDatabase) -> Project {
  Project::new(db, PathBuf::from("/test"), HashMap::new(), None)
}

// Helper to create a ProjectRedNode from frontmatter string
pub(super) fn make_root_node(db: &TypedownDatabase, content: &str) -> ProjectRedNode {
  let file = File::new(
    db,
    FileHandle::Content(
      PathBuf::from("test.td"),
      content.to_string(),
      FileMetadata::default(),
    ),
  );
  let project = Project::new(db, PathBuf::new(), HashMap::new(), None);

  parse_file(db, project, file).ast(db)
}

// Helper to get a specific field's ProjectRedNode from a root mapping node
pub(super) fn get_field_node(
  _db: &TypedownDatabase,
  root: &ProjectRedNode,
  field: &str,
) -> ProjectRedNode {
  let entries = root.mapping_entries().expect("should have entries");
  entries
    .into_iter()
    .find(|(key, _)| key == field)
    .map(|(_, value)| value)
    .unwrap_or_else(|| panic!("field '{field}' not found"))
}
