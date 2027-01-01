use super::super::resolve_inlay_hints;
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
use lsp_types::{
  InlayHintKind, InlayHintLabel, InlayHintParams, Range, TextDocumentIdentifier,
  WorkDoneProgressParams,
};
use rustc_hash::FxHashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
use typedown_lang::db::{QueryStorage, TypedownDatabase};

/* Fixtures */

const VAULT_CONFIG: &str = r#"version: "1"
vault:
  root_dir: "."
"#;

const SCHEMA_PERSON: &str = r#"---
_type: schema
properties:
  name:
    type: string
  friend:
    type: Person?
---
"#;

const CONTENT_ALICE: &str = r#"---
_type: Person
_label: "Alice Chen"
name: "Alice"
---
"#;

/* Snapshot Serializer */

// Set up a vault with bob.td containing content and serialize resolved inlay hints
pub(super) fn get_inlay_hints_snapshot(content: &str) -> String {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let types_root = root.join("_types");
  let test_path = root.join("bob.td");
  let uri = path_to_uri(&test_path, "file");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let files = FxHashMap::from_iter([
    (
      root.join("typedown.yaml"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("typedown.yaml"),
          VAULT_CONFIG.to_string(),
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
      root.join("alice.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("alice.td"),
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

  let project = Project::new(&mut db, root, files, None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  let params = InlayHintParams {
    text_document: TextDocumentIdentifier { uri },
    range: Range::default(),
    work_done_progress_params: WorkDoneProgressParams::default(),
  };

  let Some(hints) = resolve_inlay_hints(&analysis, params) else {
    return "NONE".to_string();
  };

  if hints.is_empty() {
    return "NONE".to_string();
  }

  hints
    .iter()
    .map(|hint| {
      let kind = match hint.kind {
        Some(InlayHintKind::PARAMETER) => "PARAMETER".to_string(),
        Some(InlayHintKind::TYPE) => "TYPE".to_string(),
        Some(other) => format!("{other:?}"),
        None => "NONE".to_string(),
      };
      let label = match &hint.label {
        InlayHintLabel::String(text) => text.clone(),
        InlayHintLabel::LabelParts(parts) => parts
          .iter()
          .map(|part| part.value.as_str())
          .collect::<Vec<_>>()
          .join(""),
      };
      format!(
        "[{}:{}] ({}) {}",
        hint.position.line, hint.position.character, kind, label
      )
    })
    .collect::<Vec<_>>()
    .join("\n")
}
