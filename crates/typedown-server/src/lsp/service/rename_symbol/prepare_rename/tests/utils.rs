use super::super::prepare_rename;
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
use lsp_types::{
  Position, PrepareRenameResponse, TextDocumentIdentifier, TextDocumentPositionParams,
};
use ropey::Rope;
use rustc_hash::FxHashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use typedown_incremental::QueryStorage;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};

/* Fixtures */

const VAULT_CONFIG: &str = r#"
version: "1"
vault:
  root_dir: "."
"#;

const SCHEMA_PERSON: &str = r#"---
_type: schema
properties:
  name:
    type: string
---
"#;

const CONTENT_ALICE: &str = r#"---
_type: Person
name: Alice
---
"#;

/* Setup Helpers */

fn get_vault_root() -> PathBuf {
  PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" })
}

fn extract_cursor(content: &str) -> (String, usize) {
  let offset = content
    .find('|')
    .expect("content must have a cursor marker");
  (content.replacen('|', "", 1), offset)
}

fn make_params(uri: lsp_types::Uri, content: &str, offset: usize) -> TextDocumentPositionParams {
  let rope = Rope::from(content);
  let line = rope.char_to_line(offset);
  let character = offset - rope.line_to_char(line);
  TextDocumentPositionParams {
    text_document: TextDocumentIdentifier { uri },
    position: Position {
      line: line as u32,
      character: character as u32,
    },
  }
}

fn setup(content: &str) -> (Analysis, lsp_types::Uri) {
  let root = get_vault_root();
  let types_root = root.join("_types");
  let test_path = root.join("file.td");
  let uri = path_to_uri(&test_path, "file");

  let mut db = TypedownDatabase {
    storage: QueryStorage::new(),
  };
  let config_file = File::new(
    &mut db,
    FileHandle::Content(
      root.join("typedown.yaml"),
      VAULT_CONFIG.to_string(),
      FileMetadata::default(),
    ),
  );
  let person_file = File::new(
    &mut db,
    FileHandle::Content(
      types_root.join("Person.td"),
      SCHEMA_PERSON.to_string(),
      FileMetadata::default(),
    ),
  );
  let alice_file = File::new(
    &mut db,
    FileHandle::Content(
      root.join("alice.td"),
      CONTENT_ALICE.to_string(),
      FileMetadata::default(),
    ),
  );
  let editing_file = File::new(
    &mut db,
    FileHandle::Content(
      test_path.clone(),
      content.to_string(),
      FileMetadata::default(),
    ),
  );

  let files = FxHashMap::from_iter([
    (root.join("typedown.yaml"), config_file),
    (root.join("_types/Person.td"), person_file),
    (root.join("alice.td"), alice_file),
    (test_path, editing_file),
  ]);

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

/* Snapshot Serializer */

// Run prepare_rename at the cursor marker and serialize the returned range and sliced text
pub(super) fn get_prepare_rename_snapshot(content_with_cursor: &str) -> String {
  let (raw, offset) = extract_cursor(content_with_cursor);
  let (analysis, uri) = setup(&raw);
  let Some(response) = prepare_rename(&analysis, make_params(uri, &raw, offset)) else {
    return "NONE".to_string();
  };

  match response {
    PrepareRenameResponse::Range(range) => {
      let rope = Rope::from(raw.as_str());
      let start_offset =
        rope.line_to_char(range.start.line as usize) + range.start.character as usize;
      let end_offset = rope.line_to_char(range.end.line as usize) + range.end.character as usize;
      let selected: String = rope.slice(start_offset..end_offset).into();
      format!(
        "[{}:{}-{}:{}] {:?}",
        range.start.line, range.start.character, range.end.line, range.end.character, selected
      )
    }
    other => format!("{other:?}"),
  }
}
