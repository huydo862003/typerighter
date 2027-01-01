use super::super::resolve_definition;
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
use lsp_types::{
  GotoDefinitionParams, GotoDefinitionResponse, Location, PartialResultParams, Position,
  TextDocumentIdentifier, TextDocumentPositionParams, Uri, WorkDoneProgressParams,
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

pub(super) fn get_vault_root() -> PathBuf {
  PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" })
}

// Strip the `|` extract_cursor marker from content and return its char offset
pub(super) fn extract_cursor(content: &str) -> (String, usize) {
  let offset = content
    .find('|')
    .expect("content must have a extract_cursor marker");
  (content.replacen('|', "", 1), offset)
}

// Prepare the LSP client definition request params
pub(super) fn make_params(uri: Uri, content: &str, offset: usize) -> GotoDefinitionParams {
  let rope = Rope::from(content);
  let line = rope.char_to_line(offset);
  let character = offset - rope.line_to_char(line);
  GotoDefinitionParams {
    text_document_position_params: TextDocumentPositionParams {
      text_document: TextDocumentIdentifier { uri },
      position: Position {
        line: line as u32,
        character: character as u32,
      },
    },
    work_done_progress_params: WorkDoneProgressParams::default(),
    partial_result_params: PartialResultParams::default(),
  }
}

// Build an in-memory project with a custom root and file set
pub(super) fn setup_with_vault(
  root: PathBuf,
  files: Vec<(PathBuf, String)>,
  editing_path: PathBuf,
  editing_content: String,
) -> (Analysis, Uri) {
  let uri = path_to_uri(&editing_path, "file");
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let mut file_map = FxHashMap::default();
  for (path, content) in files {
    file_map.insert(
      path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(path, content, FileMetadata::default()),
      ),
    );
  }
  file_map.insert(
    editing_path.clone(),
    File::new(
      &mut db,
      FileHandle::Content(editing_path, editing_content, FileMetadata::default()),
    ),
  );

  let project = Project::new(&mut db, root, file_map, None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  (analysis, uri)
}

// Build the default vault with typedown.yaml, Person schema, alice.td, and file.td
pub(super) fn setup(content: &str) -> (Analysis, Uri) {
  let root = get_vault_root();
  let types_root = root.join("_types");
  let test_path = root.join("file.td");
  setup_with_vault(
    root.clone(),
    vec![
      (root.join("typedown.yaml"), VAULT_CONFIG.to_string()),
      (types_root.join("Person.td"), SCHEMA_PERSON.to_string()),
      (root.join("alice.td"), CONTENT_ALICE.to_string()),
    ],
    test_path,
    content.to_string(),
  )
}

// Build a project with extra files in addition to typedown.yaml and Person.td
pub(super) fn setup_with_extra_files(
  extra_files: Vec<(PathBuf, String)>,
  editing_path: PathBuf,
  editing_content: String,
) -> (Analysis, Uri) {
  let root = get_vault_root();
  let types_root = root.join("_types");
  let mut files = vec![
    (root.join("typedown.yaml"), VAULT_CONFIG.to_string()),
    (types_root.join("Person.td"), SCHEMA_PERSON.to_string()),
  ];
  files.extend(extra_files);
  setup_with_vault(root, files, editing_path, editing_content)
}

fn get_short_uri(uri: &Uri) -> &str {
  let raw = uri.as_str();
  raw
    .strip_prefix("file:///C:")
    .or_else(|| raw.strip_prefix("file://"))
    .unwrap_or(raw)
}

fn format_location(location: &Location) -> String {
  format!(
    "{} [{}:{}-{}:{}]",
    get_short_uri(&location.uri),
    location.range.start.line,
    location.range.start.character,
    location.range.end.line,
    location.range.end.character,
  )
}

// Serialize resolve_definition output into a deterministic snapshot string
pub(super) fn get_definition_snapshot(
  analysis: &Analysis,
  uri: Uri,
  content: &str,
  offset: usize,
) -> String {
  let params = make_params(uri, content, offset);
  match resolve_definition(analysis, params) {
    None => "NONE".to_string(),
    Some(GotoDefinitionResponse::Scalar(location)) => format_location(&location),
    Some(GotoDefinitionResponse::Array(locations)) => {
      let mut lines: Vec<String> = locations.iter().map(format_location).collect();
      lines.sort();
      lines.join("\n")
    }
    Some(GotoDefinitionResponse::Link(links)) => {
      let mut lines: Vec<String> = links
        .iter()
        .map(|link| {
          format!(
            "{} [{}:{}-{}:{}]",
            get_short_uri(&link.target_uri),
            link.target_range.start.line,
            link.target_range.start.character,
            link.target_range.end.line,
            link.target_range.end.character,
          )
        })
        .collect();
      lines.sort();
      lines.join("\n")
    }
  }
}
