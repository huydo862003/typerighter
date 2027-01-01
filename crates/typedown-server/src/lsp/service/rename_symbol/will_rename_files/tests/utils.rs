use super::super::will_rename_files;
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
use lsp_types::{DocumentChangeOperation, DocumentChanges, FileRename, RenameFilesParams};
use rustc_hash::FxHashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
use typedown_lang::db::{QueryStorage, TypedownDatabase};

/* Fixtures */

const VAULT_CONFIG: &str = r#"
version: "1"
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

pub(super) const CONTENT_WITH_FREF: &str = r#"---
_type: Person
friend: fref("./alice.td")
---
"#;

pub(super) const CONTENT_WITH_ASSET_FREF: &str = r#"---
_type: Person
name: Alice
avatar: fref("./_assets/icon.svg")
---
"#;

pub(super) const CONTENT_WITH_INLINE_ASSET_FREF: &str = r#"---
_type: Person
name: Alice
avatar: fref("./icon.svg")
---
"#;

/* Setup Helpers */

fn get_vault_root() -> PathBuf {
  PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" })
}

pub(super) fn setup(editing_content: &str) -> Analysis {
  setup_with_extra_files(editing_content, vec![])
}

pub(super) fn setup_with_extra_files(
  editing_content: &str,
  extra_files: Vec<(&str, &str)>,
) -> Analysis {
  let root = get_vault_root();
  let types_root = root.join("_types");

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
      root.join("file.td"),
      editing_content.to_string(),
      FileMetadata::default(),
    ),
  );

  let mut files = FxHashMap::from_iter([
    (root.join("typedown.yaml"), config_file),
    (root.join("_types/Person.td"), person_file),
    (root.join("alice.td"), alice_file),
    (root.join("file.td"), editing_file),
  ]);

  for (relative_path, content) in extra_files {
    let path = root.join(relative_path);
    let file = File::new(
      &mut db,
      FileHandle::Content(path.clone(), content.to_string(), FileMetadata::default()),
    );
    files.insert(path, file);
  }

  let project = Project::new(&mut db, root, files, None);
  Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  )
}

fn make_params(old_relative: &str, new_relative: &str) -> RenameFilesParams {
  let root = get_vault_root();
  RenameFilesParams {
    files: vec![FileRename {
      old_uri: path_to_uri(&root.join(old_relative), "file").to_string(),
      new_uri: path_to_uri(&root.join(new_relative), "file").to_string(),
    }],
  }
}

fn get_short_uri(uri: &str) -> &str {
  uri
    .strip_prefix("file:///C:")
    .or_else(|| uri.strip_prefix("file://"))
    .unwrap_or(uri)
}

/* Snapshot Serializer */

// Execute will_rename_files and serialize all workspace edits deterministically
pub(super) fn get_will_rename_snapshot(
  analysis: &Analysis,
  old_relative: &str,
  new_relative: &str,
) -> String {
  let Some(edit) = will_rename_files(analysis, make_params(old_relative, new_relative)) else {
    return "NONE".to_string();
  };

  let mut lines = Vec::new();
  if let Some(DocumentChanges::Operations(operations)) = &edit.document_changes {
    for operation in operations {
      if let DocumentChangeOperation::Edit(document_edit) = operation {
        let short = get_short_uri(document_edit.text_document.uri.as_str());
        for edit_item in &document_edit.edits {
          if let lsp_types::OneOf::Left(text_edit) = edit_item {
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
    }
  }

  lines.sort();
  if lines.is_empty() {
    "NONE".to_string()
  } else {
    lines.join("\n")
  }
}
