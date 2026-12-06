use std::collections::HashMap;
use std::path::PathBuf;
use std::time::SystemTime;

use crate::db::derived::parse_file::parse_file;
use crate::db::types::{File, FileHandle, FileMetadata, Project};
use crate::db::{QueryStorage, TypedownDatabase};

use super::super::helpers::*;

// Parse all files from the project_tracker example through the query engine
#[test]
fn parse_all_project_tracker_files() {
  let project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .unwrap()
    .parent()
    .unwrap()
    .join("examples/project_tracker");
  if !project_dir.exists() {
    return;
  }

  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let mut file_map = HashMap::new();
  fn collect_files(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
      let path = entry.path();
      let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
      if name == "node_modules" || name == ".typedown" {
        continue;
      }
      if path.is_dir() {
        collect_files(&path, out);
      } else {
        let extension = path.extension().and_then(|extension| extension.to_str());
        let name = path.file_name().and_then(|name| name.to_str());
        if extension == Some("td") || matches!(name, Some("typedown.yaml") | Some("typedown.yml")) {
          out.push(path);
        }
      }
    }
  }
  let mut paths = Vec::new();
  collect_files(&project_dir, &mut paths);

  for path in &paths {
    let meta = std::fs::metadata(path).ok();
    let mtime = meta
      .as_ref()
      .and_then(|metadata| metadata.modified().ok())
      .unwrap_or(SystemTime::UNIX_EPOCH);
    let ctime = meta
      .as_ref()
      .and_then(|metadata| metadata.created().ok())
      .unwrap_or(mtime);
    let handle = FileHandle::Path(path.clone(), FileMetadata { mtime, ctime });
    let file = File::new(&db, handle);
    file_map.insert(path.clone(), file);
  }
  let project = Project::new(&db, project_dir, file_map.clone(), None);

  let mut sorted_files: Vec<_> = file_map.iter().collect();
  sorted_files.sort_by_key(|(path, _)| *path);
  for (path, file) in sorted_files {
    if path.extension().and_then(|extension| extension.to_str()) != Some("td") {
      continue;
    }
    let result = parse_file(&db, project, *file);
    let _ = result.diagnostics(&db);
  }
}

// Exact content from write-tests.td
#[test]
fn parse_typedown_write_tests_file() {
  let input = r#"---
_type: Task
title: "Write integration tests for auth"
status: "todo"
priority: "medium"
project: fref("/projects/website-redesign.td")
assignee: fref("/people/alice.td")
---

Depends on the auth implementation being merged first.
Tests should cover login success, login failure, session expiry, and password reset flow.
Use the existing test harness in `tests/integration/`.

## Test Cases

| Scenario | Expected Result |
|----------|----------------|
| Valid credentials | 200 with access token |
| Wrong password | 401 |
| Expired session | 401, prompt re-login |
| Password reset request | 200, email sent |
| Rate limit exceeded | 429 |

## Checklist

- [ ] Set up test database fixtures
- [ ] Write happy path tests
- [ ] Write failure and edge case tests
- [ ] Assert token expiry behavior
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  assert!(tree.contains("YamlFrontmatter"), "should have frontmatter");
  assert!(tree.contains("MdBody"), "should have markdown body");
}
