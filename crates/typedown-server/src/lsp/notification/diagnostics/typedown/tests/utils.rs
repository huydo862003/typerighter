use super::super::publish_diagnostics_for_project;
use crate::core::analysis::Analysis;
use lsp_types::{DiagnosticSeverity, NumberOrString, PublishDiagnosticsParams, Uri};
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

pub(super) fn setup(content: &str) -> Analysis {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");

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
      root.join("_types/Person.td"),
      SCHEMA_PERSON.to_string(),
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
    (root.join("_types/Person.td"), person_file),
    (test_path, test_file),
  ]);

  let project = Project::new(&mut db, root, files, None);
  Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  )
}

pub(super) fn setup_with_config(config_yaml: &str) -> Analysis {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let config_file = File::new(
    &mut db,
    FileHandle::Content(
      root.join("typedown.yaml"),
      config_yaml.to_string(),
      FileMetadata::default(),
    ),
  );

  let files = FxHashMap::from_iter([(root.join("typedown.yaml"), config_file)]);
  let project = Project::new(&mut db, root, files, None);
  Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  )
}

pub(super) fn setup_with_contract(content: &str, contract_json: &str) -> Analysis {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let contract_path = root.join(".typedown/components.json");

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
  let test_file = File::new(
    &mut db,
    FileHandle::Content(
      test_path.clone(),
      content.to_string(),
      FileMetadata::default(),
    ),
  );
  let contract_file = File::new(
    &mut db,
    FileHandle::Content(
      contract_path.clone(),
      contract_json.to_string(),
      FileMetadata::default(),
    ),
  );

  let files = FxHashMap::from_iter([
    (root.join("typedown.yaml"), config_file),
    (test_path, test_file),
    (contract_path, contract_file),
  ]);

  let project = Project::new(&mut db, root, files, Some(contract_file));
  Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  )
}

fn get_short_uri(uri: &Uri) -> &str {
  let raw = uri.as_str();
  raw
    .strip_prefix("file:///C:")
    .or_else(|| raw.strip_prefix("file://"))
    .unwrap_or(raw)
}

// Serialize project diagnostics into a deterministic snapshot string
pub(super) fn get_diagnostics_snapshot(analysis: &Analysis) -> String {
  let notifications = publish_diagnostics_for_project(analysis);
  let mut entries: Vec<(String, u32, u32, String, String)> = Vec::new();
  for notification in notifications {
    let params: PublishDiagnosticsParams =
      serde_json::from_value(notification.params).expect("valid PublishDiagnosticsParams");
    let short = get_short_uri(&params.uri).to_string();
    for diagnostic in params.diagnostics {
      let severity = match diagnostic.severity {
        Some(DiagnosticSeverity::ERROR) => "ERROR",
        Some(DiagnosticSeverity::WARNING) => "WARN",
        Some(DiagnosticSeverity::INFORMATION) => "INFO",
        Some(DiagnosticSeverity::HINT) => "HINT",
        _ => "UNKNOWN",
      };
      let code = match diagnostic.code {
        Some(NumberOrString::String(code)) => code,
        Some(NumberOrString::Number(number)) => number.to_string(),
        None => "none".to_string(),
      };
      let line = format!(
        "{} [{}:{}-{}:{}] {} {}: {}",
        short,
        diagnostic.range.start.line,
        diagnostic.range.start.character,
        diagnostic.range.end.line,
        diagnostic.range.end.character,
        severity,
        code,
        diagnostic.message,
      );
      entries.push((
        short.clone(),
        diagnostic.range.start.line,
        diagnostic.range.start.character,
        code,
        line,
      ));
    }
  }
  entries.sort_by(|left, right| {
    (&left.0, left.1, left.2, &left.3).cmp(&(&right.0, right.1, right.2, &right.3))
  });
  if entries.is_empty() {
    "NONE".to_string()
  } else {
    entries
      .into_iter()
      .map(|(_, _, _, _, line)| line)
      .collect::<Vec<_>>()
      .join("\n")
  }
}
