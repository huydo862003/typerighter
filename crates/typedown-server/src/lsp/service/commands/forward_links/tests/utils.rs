use super::super::{ForwardLinksArgs, execute};
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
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

const SCHEMA_NOTE: &str = r#"---
_type: schema
properties:
  title:
    type: string
---
"#;

const SCHEMA_CARD: &str = r#"---
_type: schema
properties:
  source:
    type: Note?
---
"#;

/* Setup Helpers */

fn get_vault_root() -> PathBuf {
  PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" })
}

pub(super) fn setup_vault(extra_files: Vec<(&str, &str)>) -> Analysis {
  let root = get_vault_root();
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let mut files = FxHashMap::default();
  let config_path = root.join("typedown.yaml");
  files.insert(
    config_path.clone(),
    File::new(
      &mut db,
      FileHandle::Content(
        config_path,
        VAULT_CONFIG.to_string(),
        FileMetadata::default(),
      ),
    ),
  );
  let note_schema_path = root.join("_types/Note.td");
  files.insert(
    note_schema_path.clone(),
    File::new(
      &mut db,
      FileHandle::Content(
        note_schema_path,
        SCHEMA_NOTE.to_string(),
        FileMetadata::default(),
      ),
    ),
  );
  let card_schema_path = root.join("_types/Card.td");
  files.insert(
    card_schema_path.clone(),
    File::new(
      &mut db,
      FileHandle::Content(
        card_schema_path,
        SCHEMA_CARD.to_string(),
        FileMetadata::default(),
      ),
    ),
  );

  for (relative_path, content) in extra_files {
    let path = root.join(relative_path);
    files.insert(
      path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(path, content.to_string(), FileMetadata::default()),
      ),
    );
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

fn get_short_uri(uri: &str) -> &str {
  uri
    .strip_prefix("file:///C:")
    .or_else(|| uri.strip_prefix("file://"))
    .unwrap_or(uri)
}

/* Snapshot Serializer */

// Execute forward_links command and serialize returned locations deterministically
pub(super) fn get_forward_links_snapshot(analysis: &Analysis, relative_path: &str) -> String {
  let path = get_vault_root().join(relative_path);
  let uri = path_to_uri(&path, "file");
  let locations = execute(
    analysis,
    ForwardLinksArgs {
      uri: uri.as_str().to_string(),
    },
  );

  if locations.is_empty() {
    return "NONE".to_string();
  }

  locations
    .iter()
    .map(|location| {
      format!(
        "{} [{}:{}-{}:{}]",
        get_short_uri(location.uri.as_str()),
        location.range.start.line,
        location.range.start.character,
        location.range.end.line,
        location.range.end.character,
      )
    })
    .collect::<Vec<_>>()
    .join("\n")
}
