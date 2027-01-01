pub use super::super::rename;
pub use crate::core::analysis::Analysis;
pub use crate::core::utils::uri::path_to_uri;
pub use lsp_types::{
  DocumentChangeOperation, DocumentChanges, Position, RenameParams, ResourceOp,
  TextDocumentIdentifier, TextDocumentPositionParams,
};
pub use ropey::Rope;
use rustc_hash::FxHashMap;
pub use std::path::PathBuf;
pub use std::sync::{Arc, Condvar, Mutex};
pub use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
pub use typedown_lang::db::{QueryStorage, TypedownDatabase};
pub use typedown_types::HashMap;

pub const VAULT_CONFIG: &str = r#"
version: "1"
vault:
root_dir: "."
"#;
pub const SCHEMA_PERSON: &str = r#"---
_type: schema
properties:
name:
  type: string
age:
  type: number
---
"#;
pub const CONTENT_ALICE: &str = r#"---
_type: Person
name: Alice
age: 30
---
"#;

pub fn cursor(content: &str) -> (String, usize) {
  let offset = content
    .find('|')
    .expect("content must have a cursor marker");
  (content.replacen('|', "", 1), offset)
}

pub fn make_params(
  uri: lsp_types::Uri,
  content: &str,
  offset: usize,
  new_name: &str,
) -> RenameParams {
  let rope = Rope::from(content);
  let line = rope.char_to_line(offset);
  let character = offset - rope.line_to_char(line);
  RenameParams {
    text_document_position: TextDocumentPositionParams {
      text_document: TextDocumentIdentifier { uri },
      position: Position {
        line: line as u32,
        character: character as u32,
      },
    },
    new_name: new_name.to_string(),
    work_done_progress_params: Default::default(),
  }
}

pub fn setup(content: &str) -> (Analysis, lsp_types::Uri) {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let typ_root = root.join("_types");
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
  let person_file = File::new(
    &mut db,
    FileHandle::Content(
      typ_root.join("Person.td"),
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

/// Serialize a WorkspaceEdit to a deterministic snapshot string
pub fn get_snapshot(edit: &lsp_types::WorkspaceEdit) -> String {
  let mut lines = vec![];
  if let Some(DocumentChanges::Operations(ops)) = &edit.document_changes {
    for op in ops {
      match op {
        DocumentChangeOperation::Edit(doc_edit) => {
          let uri = doc_edit.text_document.uri.as_str();
          let short = uri.rfind("/vault/").map_or(uri, |index| &uri[index..]);
          for edit in &doc_edit.edits {
            if let lsp_types::OneOf::Left(text_edit) = edit {
              let range = &text_edit.range;
              lines.push(format!(
                "EDIT {} [{}:{}-{}:{}] -> {:?}",
                short,
                range.start.line,
                range.start.character,
                range.end.line,
                range.end.character,
                text_edit.new_text
              ));
            }
          }
        }
        DocumentChangeOperation::Op(ResourceOp::Rename(rename_file)) => {
          let old = rename_file.old_uri.as_str();
          let new = rename_file.new_uri.as_str();
          let old_short = old.rfind("/vault/").map_or(old, |index| &old[index..]);
          let new_short = new.rfind("/vault/").map_or(new, |index| &new[index..]);
          lines.push(format!("RENAME {} -> {}", old_short, new_short));
        }
        _ => {}
      }
    }
  }
  lines.sort();
  lines.join(
    r"
",
  )
}

// Rename an identifier in _type position
