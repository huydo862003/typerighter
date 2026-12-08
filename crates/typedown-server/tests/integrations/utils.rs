use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::time::SystemTime;

use ignore::WalkBuilder;
use tempfile::TempDir;
use typedown_incremental::{CacheSession, CacheStats, InputId, SerializableQueryDatabase};
use typedown_lang::db::derived::name_resolver::resolution_index::find_transitive_referrers;
use typedown_lang::db::types::{AssetKind, File, FileHandle, FileMetadata, Project};
use typedown_lang::db::utils::is_content_file;
use typedown_lang::db::{QueryStorage, TypedownDatabase};
use typedown_types::path::normalize_path;

use super::server_simulation::run_diagnostics;

static SHARED_EXAMPLE_DB: OnceLock<TypedownDatabase> = OnceLock::new();

pub fn get_example_vault() -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .unwrap()
    .parent()
    .unwrap()
    .join("examples/project_tracker")
}

pub fn get_shared_example_db() -> &'static TypedownDatabase {
  SHARED_EXAMPLE_DB.get_or_init(|| {
    let source = get_example_vault();
    setup_db_fresh(&source)
  })
}

pub fn get_affected_paths(
  db: &TypedownDatabase,
  project: Project,
  changed_path: &Path,
  root_dir: &Path,
) -> Vec<String> {
  let changed_file = match project.files(db).get(changed_path) {
    Some(file) => *file,
    None => return vec![],
  };
  find_transitive_referrers(db, project, changed_file)
    .into_iter()
    .filter_map(|file| {
      let path = file.handle(db).path()?.clone();
      path.strip_prefix(root_dir).ok().map(normalize_path)
    })
    .collect()
}

pub fn dump_stats(project_dir: &Path) -> CacheStats {
  let db = setup_db_fresh(project_dir);
  run_diagnostics(&db);
  db.dump().stats()
}

pub fn setup_project() -> (TempDir, PathBuf) {
  let source = get_example_vault();
  assert!(source.exists(), "examples/project_tracker must exist");
  let tmp = TempDir::new().unwrap();
  let project_dir = tmp.path().join("project_tracker");
  copy_dir_recursive(&source, &project_dir);
  (tmp, project_dir)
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

pub fn setup_db_fresh(project_dir: &Path) -> TypedownDatabase {
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  register_project_fresh(&db, project_dir);
  db
}

// Reuses cached File/Project IDs to avoid unnecessary invalidation
// This mirrors what AnalysisHost::new does so the incremental cache can match entries and skip recomputation
pub fn setup_db_cached(cache_dir: &Path, project_dir: &Path) -> TypedownDatabase {
  let (_session, data) = CacheSession::open(cache_dir).unwrap();
  let serialized = data.expect("cache should exist");
  let arc = QueryStorage::from_serialized(serialized);
  let mut db = TypedownDatabase {
    storage: Arc::try_unwrap(arc).unwrap_or_else(|arc| (*arc).clone()),
  };
  register_project_cached(&mut db, project_dir);
  db
}

// Spawn a child process to run a specific test in an isolated session
// Child processes get clean statics, which is needed for incremental cache tests
pub fn run_child_test(test_name: &str, envs: &[(&str, &str)]) {
  let mut cmd = Command::new(std::env::current_exe().unwrap());
  for (key, value) in envs {
    cmd.env(key, value);
  }
  let output = cmd
    .arg(test_name)
    .arg("--exact")
    .arg("--nocapture")
    .output()
    .expect("failed to spawn child process");

  let stdout = String::from_utf8_lossy(&output.stdout);
  let stderr = String::from_utf8_lossy(&output.stderr);

  if !output.status.success() {
    panic!("Child session failed:\nstdout: {stdout}\nstderr: {stderr}");
  }

  assert!(
    !stdout.contains("running 0 tests"),
    "Child session matched 0 tests for `{test_name}`:\nstdout: {stdout}\nstderr: {stderr}"
  );
}

fn register_project_fresh(db: &TypedownDatabase, project_dir: &Path) {
  let mut files = HashMap::new();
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
  Project::new(db, project_dir.to_path_buf(), files, None);
}

fn register_project_cached(db: &mut TypedownDatabase, project_dir: &Path) {
  let cached_files: HashMap<PathBuf, File> = File::iter(db)
    .into_iter()
    .filter_map(|file| {
      let handle = file.handle(db);
      handle.path().cloned().map(|path| (path, file))
    })
    .collect();

  let mut files = HashMap::new();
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
    let file = if let Some(&cached) = cached_files.get(&path) {
      cached.set_handle(db, handle);
      cached
    } else {
      File::new(db, handle)
    };
    files.insert(path, file);
  }

  let cached_project = Project::iter(db)
    .into_iter()
    .find(|project| *project.root_dir(db) == project_dir);
  if let Some(project) = cached_project {
    project.set_files(db, files);
  } else {
    Project::new(db, project_dir.to_path_buf(), files, None);
  }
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
