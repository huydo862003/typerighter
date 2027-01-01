pub(super) use super::super::find_references;
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
use lsp_types::{
  PartialResultParams, Position, ReferenceContext, ReferenceParams, TextDocumentIdentifier,
  TextDocumentPositionParams, Uri, WorkDoneProgressParams,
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
---
"#;

pub(super) const CONTENT_ALICE: &str = r#"---
_type: Person
name: Alice
age: 30
---
"#;

pub(super) const CONTENT_BOB: &str = r#"---
_type: Person
name: Bob
age: 25
---
"#;

pub(super) fn cursor(content: &str) -> (String, usize) {
  let offset = content
    .find('|')
    .expect("content must have a cursor marker");
  (content.replacen('|', "", 1), offset)
}

pub(super) fn make_params(
  uri: Uri,
  content: &str,
  offset: usize,
  include_declaration: bool,
) -> ReferenceParams {
  let rope = Rope::from(content);
  let line = rope.char_to_line(offset);
  let character = offset - rope.line_to_char(line);
  ReferenceParams {
    text_document_position: TextDocumentPositionParams {
      text_document: TextDocumentIdentifier { uri },
      position: Position {
        line: line as u32,
        character: character as u32,
      },
    },
    work_done_progress_params: WorkDoneProgressParams::default(),
    partial_result_params: PartialResultParams::default(),
    context: ReferenceContext {
      include_declaration,
    },
  }
}

pub(super) fn setup_with_files(
  test_path: PathBuf,
  extra_files: Vec<(PathBuf, String)>,
) -> (Analysis, Uri) {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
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
      root.join("_types/Person.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("_types/Person.td"),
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
      root.join("bob.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("bob.td"),
          CONTENT_BOB.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
  ]);
  for (path, content) in extra_files {
    files.insert(
      path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(path, content, FileMetadata::default()),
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

pub(super) fn setup(editing_path: PathBuf, editing_content: &str) -> (Analysis, Uri) {
  setup_with_files(
    editing_path.clone(),
    vec![(editing_path, editing_content.to_string())],
  )
}
