//! Typecheck pipeline helpers for tests

use std::collections::HashMap;
use std::path::PathBuf;

use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::typecheck::typecheck;
use crate::db::types::{File, FileHandle, FileMetadata, Project};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::tests::utils::diagnostic::{format_diagnostics, format_diagnostics_with_spans};
use crate::tests::utils::fixture::load_vault_fixture;

// Typecheck a fixture file, returning formatted diagnostic codes and messages
pub fn typecheck_file(vault: &str, file: &str) -> String {
  let (db, project, td_file) = load_vault_fixture(vault, file);
  let root_node = parse_file(&db, project, td_file).value(&db).ast.clone();
  let result = typecheck(&db, root_node);
  format_diagnostics(&result.value(&db).diagnostics.clone())
}

// Typecheck a fixture file, returning formatted diagnostics with byte spans and source slices
pub fn typecheck_file_spans(vault: &str, file: &str) -> String {
  let (db, project, td_file) = load_vault_fixture(vault, file);
  let source = td_file
    .value(&db)
    .handle
    .clone()
    .read_to_string()
    .expect("should read fixture file");
  let root_node = parse_file(&db, project, td_file).value(&db).ast.clone();
  let result = typecheck(&db, root_node);
  format_diagnostics_with_spans(&result.value(&db).diagnostics.clone(), &source)
}

// Build an in-memory vault from inline (path, content) pairs and return formatted diagnostic spans
pub fn typecheck_inline_vault_spans(files: Vec<(&str, &str)>, target_path: &str) -> String {
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let root = PathBuf::from("/vault");
  let mut file_map: HashMap<PathBuf, File> = HashMap::new();
  let mut target_file = None;
  let mut target_source = None;

  for (path, content) in &files {
    let full_path = root.join(path);
    let file = File::new(
      &mut db,
      FileHandle::Content(
        full_path.clone(),
        content.to_string(),
        FileMetadata::default(),
      ),
    );
    if *path == target_path {
      target_file = Some(file);
      target_source = Some(*content);
    }
    file_map.insert(full_path, file);
  }

  let target_file = target_file.expect("target_path not found in files");
  let target_source = target_source.expect("target_source not found");
  let project = Project::new(&mut db, root, file_map, None);
  let root_node = parse_file(&db, project, target_file).value(&db).ast.clone();
  let result = typecheck(&db, root_node);
  format_diagnostics_with_spans(&result.value(&db).diagnostics.clone(), target_source)
}
