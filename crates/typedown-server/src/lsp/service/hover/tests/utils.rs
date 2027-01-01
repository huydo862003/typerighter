use super::super::resolve_hover;
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
use lsp_types::{
  HoverContents, HoverParams, Position, TextDocumentIdentifier, TextDocumentPositionParams, Uri,
  WorkDoneProgressParams,
};
use ropey::Rope;
use rustc_hash::FxHashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
use typedown_lang::db::{QueryStorage, TypedownDatabase};

pub(super) const VAULT_CONFIG: &str = r#"version: "1"
vault:
  root_dir: "."
"#;

pub(super) const SCHEMA_PERSON: &str = r#"---
_type: schema
properties:
  name:
    type: string
  age:
    type: number
  nickname:
    type: string
    optional: true
---
"#;

pub(super) const CONTENT_ALICE: &str = r#"---
_type: Person
_label: "Alice Chen"
name: "Alice"
age: 30
---
"#;

// Strip the `|` cursor marker from content and return its char offset
pub(super) fn extract_cursor(content: &str) -> (String, usize) {
  let offset = content
    .find('|')
    .expect("content must have a cursor marker");
  (content.replacen('|', "", 1), offset)
}

// Prepare the LSP client hover request params
pub(super) fn make_params(uri: Uri, content: &str, offset: usize) -> HoverParams {
  let rope = Rope::from(content);
  let line = rope.char_to_line(offset);
  let character = offset - rope.line_to_char(line);
  HoverParams {
    text_document_position_params: TextDocumentPositionParams {
      text_document: TextDocumentIdentifier { uri },
      position: Position {
        line: line as u32,
        character: character as u32,
      },
    },
    work_done_progress_params: WorkDoneProgressParams::default(),
  }
}

// Build the default vault with typedown.yaml, Person schema, and file.td
pub(super) fn setup(content: &str) -> (Analysis, Uri) {
  setup_vault(content, None)
}

// Build the default vault plus alice.td for link and fref hover tests
pub(super) fn setup_with_alice(content: &str) -> (Analysis, Uri) {
  setup_vault(content, Some(CONTENT_ALICE))
}

fn setup_vault(content: &str, alice_content: Option<&str>) -> (Analysis, Uri) {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let types_root = root.join("_types");

  let test_path = root.join("file.td");
  let uri = path_to_uri(&test_path, "file");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let mut files = FxHashMap::from_iter([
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
      test_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(test_path, content.to_string(), FileMetadata::default()),
      ),
    ),
  ]);

  if let Some(alice) = alice_content {
    let alice_path = root.join("alice.td");
    files.insert(
      alice_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(alice_path, alice.to_string(), FileMetadata::default()),
      ),
    );
  }

  let project = Project::new(&mut db, root, files, None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  (analysis, uri)
}

pub(super) fn setup_with_contract(content: &str, contract_json: &str) -> (Analysis, Uri) {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let uri = path_to_uri(&test_path, "file");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let config_file = File::new(
    &mut db,
    FileHandle::Content(
      root.join("typedown.yaml"),
      VAULT_CONFIG.to_string(),
      FileMetadata::default(),
    ),
  );
  let contract_path = root.join(".typedown/components.json");
  let contract_file = File::new(
    &mut db,
    FileHandle::Content(
      contract_path.clone(),
      contract_json.to_string(),
      FileMetadata::default(),
    ),
  );
  let test_file = File::new(
    &mut db,
    FileHandle::Content(
      test_path.clone(),
      content.to_string(),
      FileMetadata::default(),
    ),
  );

  let files = FxHashMap::from_iter([
    (root.join("typedown.yaml"), config_file),
    (contract_path, contract_file),
    (test_path, test_file),
  ]);

  let project = Project::new(&mut db, root, files, Some(contract_file));
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  (analysis, uri)
}

// Serialize resolve_hover output into a deterministic snapshot string
pub(super) fn get_hover_snapshot(
  analysis: &Analysis,
  uri: Uri,
  content: &str,
  offset: usize,
) -> String {
  let params = make_params(uri, content, offset);
  match resolve_hover(analysis, params) {
    None => "NONE".to_string(),
    Some(hover) => match hover.contents {
      HoverContents::Markup(markup) => markup
        .value
        .replace("C:\\vault\\", "/vault/")
        .replace("C:\\vault", "/vault"),
      other => format!("{other:?}"),
    },
  }
}
