pub(super) use super::super::fixtures::*;
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
use lsp_types::{CompletionResponse, CompletionTextEdit, Uri};
use rustc_hash::FxHashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
use typedown_lang::db::{QueryStorage, TypedownDatabase};

// Build a vault whose vault.root_dir points to a nested subdirectory ("vault")
pub(super) fn setup_nested_vault(content: &str) -> (Analysis, Uri) {
  let project_root = PathBuf::from(if cfg!(windows) {
    "C:\\project"
  } else {
    "/project"
  });
  let vault_root = project_root.join("vault");
  let types_root = vault_root.join("_types");
  let test_path = vault_root.join("file.td");
  let uri = path_to_uri(&test_path, "file");

  let nested_config = r#"version: "1"
vault:
  root_dir: "vault"
"#;

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let files = FxHashMap::from_iter([
    (
      project_root.join("typedown.yaml"),
      File::new(
        &mut db,
        FileHandle::Content(
          project_root.join("typedown.yaml"),
          nested_config.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      types_root.join("Person.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          types_root.join("Person.td"),
          SCHEMA_PERSON.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      types_root.join("Directory.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          types_root.join("Directory.td"),
          SCHEMA_DIRECTORY.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      vault_root.join("alice.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          vault_root.join("alice.td"),
          CONTENT_ALICE.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      test_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(test_path, content.to_string(), FileMetadata::default()),
      ),
    ),
  ]);

  let project = Project::new(&mut db, project_root, files, None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  (analysis, uri)
}

// Serialize typedown completion items into a deterministic snapshot string
pub(super) fn get_completion_snapshot(
  analysis: &Analysis,
  uri: Uri,
  content: &str,
  offset: usize,
) -> String {
  let params = make_params(uri, content, offset);
  let Some(response) = completion(analysis, params) else {
    return "NONE".to_string();
  };
  let items = match response {
    CompletionResponse::Array(items) => items,
    CompletionResponse::List(list) => list.items,
  };
  let mut lines: Vec<String> = items
    .iter()
    .map(|item| {
      let kind = item
        .kind
        .map(|item_kind| format!("{item_kind:?}"))
        .unwrap_or_else(|| "None".to_string());
      let mut parts = vec![format!("[{kind}] {}", item.label)];
      if let Some(detail) = &item.detail {
        parts.push(format!("detail={detail:?}"));
      }
      if let Some(insert_text) = &item.insert_text {
        parts.push(format!("insert={insert_text:?}"));
      }
      if let Some(text_edit) = &item.text_edit {
        let edit_text = match text_edit {
          CompletionTextEdit::Edit(edit) => format!(
            "[{}:{}-{}:{}]=>{:?}",
            edit.range.start.line,
            edit.range.start.character,
            edit.range.end.line,
            edit.range.end.character,
            edit.new_text
          ),
          CompletionTextEdit::InsertAndReplace(entry) => format!(
            "insert[{}:{}-{}:{}]/replace[{}:{}-{}:{}]=>{:?}",
            entry.insert.start.line,
            entry.insert.start.character,
            entry.insert.end.line,
            entry.insert.end.character,
            entry.replace.start.line,
            entry.replace.start.character,
            entry.replace.end.line,
            entry.replace.end.character,
            entry.new_text
          ),
        };
        parts.push(format!("edit={edit_text}"));
      }
      if let Some(filter_text) = &item.filter_text {
        parts.push(format!("filter={filter_text:?}"));
      }
      parts.join(" | ")
    })
    .collect();
  lines.sort();
  if lines.is_empty() {
    "EMPTY".to_string()
  } else {
    lines.join("\n")
  }
}
