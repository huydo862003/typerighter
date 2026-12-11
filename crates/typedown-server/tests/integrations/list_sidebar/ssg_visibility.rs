use std::collections::HashMap;
use std::path::PathBuf;

use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
use typedown_lang::db::utils::{is_content_file, is_internal_file};
use typedown_lang::db::{QueryStorage, TypedownDatabase};
use typedown_lang::integrations::export::{export_page_resource_nav, export_ssg_flags};
use typedown_types::path::normalize_path;

use super::utils::{get_sidebar_paths_for_vault, list_sidebar_paths, make_vault};
use crate::utils::get_shared_example_db;

#[test]
fn list_sidebar_should_exclude_files_when_show_in_sidebar_is_disabled() {
  // Build a minimal in-memory vault with one visible and one hidden file
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let vault = PathBuf::from("/test_vault");
  let config_path = vault.join("typedown.yaml");
  let visible_path = vault.join("vault/visible.td");
  let hidden_path = vault.join("vault/hidden.td");

  let config_file = File::new(
    &mut db,
    FileHandle::Content(
      config_path.clone(),
      r#"version: "1.0.0"
vault:
  root_dir: "vault"
"#
      .to_string(),
      FileMetadata::default(),
    ),
  );

  let visible_file = File::new(
    &mut db,
    FileHandle::Content(
      visible_path.clone(),
      r#"---
_label: "Visible Page"
---

This page is visible.
"#
      .to_string(),
      FileMetadata::default(),
    ),
  );

  let hidden_file = File::new(
    &mut db,
    FileHandle::Content(
      hidden_path.clone(),
      r#"---
_label: "Hidden Page"
_ssg:
  show_in_sidebar: false
---

This page is hidden.
"#
      .to_string(),
      FileMetadata::default(),
    ),
  );

  let files: HashMap<PathBuf, File> = [
    (config_path.clone(), config_file),
    (visible_path.clone(), visible_file),
    (hidden_path.clone(), hidden_file),
  ]
  .into_iter()
  .collect();

  let project = Project::new(&mut db, vault.clone(), files, None);
  let config = get_vault_config(&db, project);
  let root_dir = config.value(&db).root_dir.clone();
  let project_files = project.value(&db).files.clone();

  // Visible file should not be hidden
  let visible = *project_files.get(&visible_path).unwrap();
  assert!(
    export_ssg_flags(&db, project, visible).show_in_sidebar,
    "visible.td should not be hidden"
  );

  // Hidden file should be detected as hidden
  let hidden = *project_files.get(&hidden_path).unwrap();
  assert!(
    !export_ssg_flags(&db, project, hidden).show_in_sidebar,
    "hidden.td with _ssg.show_in_sidebar: false should be hidden"
  );

  // Sidebar listing should contain visible but not hidden
  let sidebar_paths: Vec<String> = project_files
    .iter()
    .filter(|(path, _)| {
      path.starts_with(&root_dir) && is_content_file(path) && !is_internal_file(path)
    })
    .filter(|(_, file)| export_ssg_flags(&db, project, **file).show_in_sidebar)
    .filter_map(|(path, file)| {
      export_page_resource_nav(&db, project, *file)?;
      Some(normalize_path(path.strip_prefix(&root_dir).unwrap_or(path)))
    })
    .collect();

  assert!(
    sidebar_paths.iter().any(|path| path.contains("visible")),
    "visible.td should appear in sidebar: {sidebar_paths:?}"
  );
  assert!(
    !sidebar_paths.iter().any(|path| path.contains("hidden")),
    "hidden.td should not appear in sidebar: {sidebar_paths:?}"
  );
}

#[test]
fn list_sidebar_should_include_example_vault_pages_without_ssg_frontmatter() {
  let (db, project) = get_shared_example_db();
  let paths = list_sidebar_paths(db, project);
  assert!(!paths.is_empty(), "sidebar should have entries");
}

#[test]
fn list_sidebar_should_include_all_files_when_ssg_is_omitted() {
  // No _ssg field - all files should be visible
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let vault = PathBuf::from("/vault_no_ssg");
  let files = make_vault(
    &mut db,
    &vault,
    &[
      (
        "index.td",
        r#"---
_label: "Home"
---
"#,
      ),
      (
        "people/index.td",
        r#"---
_label: "People"
---
"#,
      ),
      (
        "people/alice.td",
        r#"---
_label: "Alice"
---
"#,
      ),
    ],
  );
  let paths = get_sidebar_paths_for_vault(&mut db, &vault, files);

  assert_eq!(paths.len(), 3, "all files should appear: {paths:?}");
}

#[test]
fn list_sidebar_should_include_file_when_show_in_sidebar_is_enabled() {
  // Explicit show_in_sidebar: true - all files visible
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let vault = PathBuf::from("/vault_ssg_true");
  let files = make_vault(
    &mut db,
    &vault,
    &[
      (
        "people/index.td",
        r#"---
_ssg:
  show_in_sidebar: true
---
"#,
      ),
      (
        "people/alice.td",
        r#"---
_label: "Alice"
---
"#,
      ),
    ],
  );
  let paths = get_sidebar_paths_for_vault(&mut db, &vault, files);

  assert!(
    paths.iter().any(|path| path.contains("alice")),
    "alice should be visible: {paths:?}"
  );
  assert!(
    paths.iter().any(|path| path.contains("index")),
    "index should be visible: {paths:?}"
  );
}
