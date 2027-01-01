use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;
use typedown_types::HashMap;

use ignore::WalkBuilder;
use tempfile::TempDir;
use typedown_lang::db::derived::name_resolver::resolution_index::find_transitive_referrers;
use typedown_lang::db::types::{AssetKind, File, FileHandle, FileMetadata, Project};
use typedown_lang::db::utils::is_content_file;
use typedown_lang::db::{QueryStorage, TypedownDatabase};
use typedown_types::path::normalize_path;

static SHARED_EXAMPLE_DB: OnceLock<(TypedownDatabase, Project)> = OnceLock::new();

pub fn get_example_vault() -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .unwrap()
    .parent()
    .unwrap()
    .join("examples/project_tracker")
}

pub fn get_shared_example_db() -> (&'static TypedownDatabase, Project) {
  let (db, project) = SHARED_EXAMPLE_DB.get_or_init(|| {
    let source = get_example_vault();
    setup_db_fresh(&source)
  });
  (db, *project)
}

pub fn get_affected_paths(
  db: &TypedownDatabase,
  project: Project,
  changed_path: &Path,
  root_dir: &Path,
) -> Vec<String> {
  let changed_file = match project.value(db).files.get(changed_path) {
    Some(file) => *file,
    None => return vec![],
  };
  find_transitive_referrers(db, project, changed_file)
    .into_iter()
    .filter_map(|file| {
      let path = file.value(db).handle.path()?.clone();
      path.strip_prefix(root_dir).ok().map(normalize_path)
    })
    .collect()
}

// Create a temp directory with two independent vault projects
pub fn setup_two_projects() -> TempDir {
  let tmp = TempDir::new().unwrap();

  // Project A
  let project_a = tmp.path().join("project_a");
  copy_dir_recursive(&get_example_vault(), &project_a);

  // Project B: a minimal vault
  let project_b = tmp.path().join("project_b");
  std::fs::create_dir_all(project_b.join("_types")).unwrap();
  std::fs::write(
    project_b.join("typedown.yaml"),
    r#"version: "1.0.0"
vault:
  root_dir: "."
"#,
  )
  .unwrap();
  std::fs::write(
    project_b.join("_types/Note.td"),
    r#"---
_type: schema
properties:
  title:
    type: string
---
"#,
  )
  .unwrap();
  std::fs::write(
    project_b.join("hello.td"),
    r#"---
_type: Note
title: "Hello"
---
"#,
  )
  .unwrap();

  tmp
}

pub fn setup_db_fresh(project_dir: &Path) -> (TypedownDatabase, Project) {
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let project = register_project_fresh(&mut db, project_dir);
  (db, project)
}

fn register_project_fresh(db: &mut TypedownDatabase, project_dir: &Path) -> Project {
  let mut files = HashMap::default();
  for path in scan_project_files(project_dir) {
    let meta = std::fs::metadata(&path).ok();
    let mtime = meta
      .as_ref()
      .and_then(|metadata| metadata.modified().ok())
      .unwrap_or(SystemTime::UNIX_EPOCH);
    let ctime = meta
      .as_ref()
      .and_then(|metadata| metadata.created().ok())
      .unwrap_or(mtime);
    let handle = FileHandle::Path(path.clone(), FileMetadata { mtime, ctime });
    let file = File::new(db, handle);
    files.insert(path, file);
  }
  Project::new(db, project_dir.to_path_buf(), files, None)
}

pub fn scan_project_files(dir: &Path) -> Vec<PathBuf> {
  let root = dir;
  WalkBuilder::new(dir)
    .hidden(true)
    .git_ignore(true)
    .build()
    .flatten()
    .filter_map(|entry| {
      let path = entry.into_path();
      if !path.is_file() {
        return None;
      }
      let is_asset = path
        .extension()
        .and_then(|ext| ext.to_str())
        .and_then(AssetKind::from_extension)
        .is_some();
      let name = path.file_name().and_then(|name| name.to_str());
      if is_content_file(&path)
        || is_asset
        || (path.parent() == Some(root)
          && matches!(name, Some("typedown.yaml") | Some("typedown.yml")))
      {
        Some(path)
      } else {
        None
      }
    })
    .collect()
}

// Preserves file modification times so incremental cache sees unchanged files
pub fn copy_dir_recursive(src: &Path, dst: &Path) {
  std::fs::create_dir_all(dst).unwrap();
  for entry in std::fs::read_dir(src).unwrap().flatten() {
    let src_path = entry.path();
    let dst_path = dst.join(entry.file_name());
    // Skip cache and node_modules to avoid stale data and symlinked .td files
    let name = entry.file_name();
    if name == ".typedown" || name == "node_modules" {
      continue;
    }
    if src_path.is_dir() {
      copy_dir_recursive(&src_path, &dst_path);
    } else {
      std::fs::copy(&src_path, &dst_path).unwrap();
      if let Ok(meta) = entry.metadata()
        && let Ok(mtime) = meta.modified()
      {
        let _ = std::fs::File::options()
          .write(true)
          .open(&dst_path)
          .and_then(|file| file.set_times(std::fs::FileTimes::new().set_modified(mtime)));
      }
    }
  }
}
