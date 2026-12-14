use super::super::AnalysisHost;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::parse_file::parse_file;

/* Fixtures */

const VAULT_CONFIG: &str = r#"version: "1"
vault:
  root_dir: "."
"#;

const CONTENT: &str = r#"---
_type: schema
properties:
  name:
    type: string
---
"#;

/* Setup Helpers */

pub(super) fn setup() -> (tempfile::TempDir, AnalysisHost) {
  let dir = tempfile::TempDir::new().unwrap();
  let root = dir.path().to_path_buf();

  std::fs::write(root.join("typedown.yaml"), VAULT_CONFIG).unwrap();
  std::fs::create_dir_all(root.join("_types")).unwrap();
  std::fs::write(root.join("_types/Person.td"), CONTENT).unwrap();

  let db = TypedownDatabase {
    storage: typedown_lang::db::QueryStorage::default(),
  };
  let host = AnalysisHost::new(db, root).unwrap();
  (dir, host)
}

pub(super) fn set_open_file(host: &mut AnalysisHost, path: PathBuf, content: &str) {
  let rope = ropey::Rope::from_str(content);
  Arc::make_mut(&mut host.open_files).insert(path, rope);
}

fn normalize_relative(path: &Path, root: &Path) -> String {
  path
    .strip_prefix(root)
    .unwrap_or(path)
    .to_string_lossy()
    .replace('\\', "/")
}

/* Snapshot Serializer */

// Capture tracked project files, parse/symbol status, vault config root match, and open editor ropes
pub(super) fn get_host_state_snapshot(host: &AnalysisHost, root: &Path) -> String {
  let analysis = host.snapshot();
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let config_root_matches = *get_vault_config(db, project).get().value(db).root_dir == *root;
  let mut lines = vec![format!("CONFIG_ROOT_MATCHES {config_root_matches}")];

  let mut file_entries: Vec<(String, bool, bool)> = project
    .value(db)
    .files
    .iter()
    .map(|(path, file)| {
      let relative = normalize_relative(path, root);
      let parsed = !parse_file(db, project, *file)
        .get()
        .value(db)
        .ast
        .text()
        .is_empty();
      let has_symbol = file_symbol(db, project, *file)
        .get()
        .value(db)
        .value
        .is_some();
      (relative, parsed, has_symbol)
    })
    .collect();
  file_entries.sort_by(|left, right| left.0.cmp(&right.0));

  for (relative, parsed, has_symbol) in file_entries {
    lines.push(format!(
      "FILE {relative} parsed={parsed} symbol={has_symbol}"
    ));
  }

  let mut open_entries: Vec<(String, String)> = host
    .open_files
    .iter()
    .map(|(path, rope)| (normalize_relative(path, root), rope.to_string()))
    .collect();
  open_entries.sort_by(|left, right| left.0.cmp(&right.0));

  for (relative, content) in open_entries {
    lines.push(format!("OPEN {relative} -> {content:?}"));
  }

  lines.join("\n")
}
