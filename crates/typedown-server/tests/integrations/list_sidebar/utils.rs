use std::collections::HashMap;
use std::path::{Path, PathBuf};

use typedown_incremental::InputId;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
use typedown_lang::db::utils::{is_content_file, is_internal_file};
use typedown_lang::integrations::export::{export_page_resource_nav, export_ssg_flags};
use typedown_types::path::normalize_path;

pub fn list_sidebar_paths(db: &TypedownDatabase) -> Vec<String> {
  let project = Project::iter(db)
    .into_iter()
    .next()
    .expect("project should exist");
  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let files = project.files(db);

  let mut paths: Vec<String> = files
    .iter()
    .filter(|(path, _)| {
      path.starts_with(&root_dir) && is_content_file(path) && !is_internal_file(path)
    })
    .filter(|(_, file)| export_ssg_flags(db, project, **file).show_in_sidebar)
    .filter_map(|(path, file)| {
      export_page_resource_nav(db, project, *file)?;
      Some(normalize_path(path.strip_prefix(&root_dir).unwrap_or(path)))
    })
    .collect();

  paths.sort();
  paths
}

// Build an in-memory vault and return vault-relative sidebar paths using the same two-pass filtering logic as list_sidebar in server.rs
pub fn get_sidebar_paths_for_vault(
  db: &TypedownDatabase,
  vault: &Path,
  files: HashMap<PathBuf, File>,
) -> Vec<String> {
  let project = Project::new(db, vault.into(), files, None);
  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let project_files = project.files(db);

  let entries: Vec<_> = project_files
    .iter()
    .filter(|(path, _)| {
      path.starts_with(&root_dir) && is_content_file(path) && !is_internal_file(path)
    })
    .map(|(path, file)| {
      (
        normalize_path(path.strip_prefix(&root_dir).unwrap_or(path)),
        *file,
      )
    })
    .collect();

  let mut paths: Vec<String> = entries
    .into_iter()
    .filter(|(_, file)| export_ssg_flags(db, project, *file).show_in_sidebar)
    .filter_map(|(relative, file)| {
      export_page_resource_nav(db, project, file)?;
      Some(relative)
    })
    .collect();

  paths.sort();
  paths
}

pub fn make_vault(
  db: &TypedownDatabase,
  vault: &Path,
  td_files: &[(&str, &str)],
) -> HashMap<PathBuf, File> {
  let config_path = vault.join("typedown.yaml");
  let mut files: HashMap<PathBuf, File> = HashMap::new();

  files.insert(
    config_path.clone(),
    File::new(
      db,
      FileHandle::Content(
        config_path,
        r#"version: "1.0.0"
vault:
  root_dir: "vault"
"#
        .to_string(),
        FileMetadata::default(),
      ),
    ),
  );

  for (rel, body) in td_files {
    let path = vault.join("vault").join(rel);
    files.insert(
      path.clone(),
      File::new(
        db,
        FileHandle::Content(path, body.to_string(), FileMetadata::default()),
      ),
    );
  }

  files
}
