//! Fixture loading and factory helpers for tests

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use typedown_types::HashMap;

use typedown_incremental::query_derived;

use crate::db::derived::parse_file::parse_file;
use crate::db::types::*;
use crate::db::utils::is_content_file;
use crate::db::{QueryStorage, TypedownDatabase};

// Create a fresh TypedownDatabase
pub fn make_db() -> TypedownDatabase {
  TypedownDatabase {
    storage: QueryStorage::default(),
  }
}

// Create an empty project rooted at /test with no files
pub fn make_project(db: &mut TypedownDatabase) -> Project {
  Project::new(db, PathBuf::from("/test"), HashMap::default(), None)
}

// Parse inline content into a root ProjectRedNode
pub fn make_root_node(db: &mut TypedownDatabase, content: &str) -> ProjectRedNode {
  let file = File::new(
    db,
    FileHandle::Content(
      PathBuf::from("test.td"),
      content.to_string(),
      FileMetadata::default(),
    ),
  );
  let project = Project::new(db, PathBuf::new(), HashMap::default(), None);
  parse_file(db, project, file).value(db).ast.clone()
}

// Extract a named field's value node from a root mapping
pub fn get_field_node(root: &ProjectRedNode, field: &str) -> ProjectRedNode {
  let entries = root.mapping_entries().expect("should have entries");
  entries
    .into_iter()
    .find(|(key, _)| key == field)
    .map(|(_, value)| value)
    .unwrap_or_else(|| panic!("field '{field}' not found"))
}

// Load a vault fixture relative to the calling source file
pub fn load_local_vault(
  caller_file: &str,
  subdir: &str,
  file_path: &str,
) -> (TypedownDatabase, Project, File) {
  let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
  let workspace_root = crate_dir
    .parent()
    .and_then(|p| p.parent())
    .unwrap_or(crate_dir);
  let vault_dir = workspace_root
    .join(caller_file)
    .parent()
    .unwrap()
    .join(subdir);
  let vault_dir = fs::canonicalize(&vault_dir).unwrap_or(vault_dir);
  load_vault_from_dir(vault_dir, file_path)
}

// Wrap a number value in a tracked TdNumberObj
#[query_derived(TypedownDatabase)]
pub fn make_number_obj<'db>(db: &'db TypedownDatabase, value: u64) -> TdNumberObj<'db> {
  TdNumberObj::new(db, f64::from_bits(value))
}

// Wrap a file reference in a tracked TdBlobObj
#[query_derived(TypedownDatabase)]
pub fn make_blob_obj<'db>(
  db: &'db TypedownDatabase,
  asset_kind: AssetKind,
  file: File,
) -> TdBlobObj<'db> {
  TdBlobObj::new(db, asset_kind, file)
}

pub struct Fixture {
  pub path: PathBuf,
  pub contents: String,
}

// Resolve a path relative to CARGO_MANIFEST_DIR (for collocated test fixtures)
fn get_crate_fixture_path(relative_dir: &str) -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_dir)
}

// Load all files in a directory relative to CARGO_MANIFEST_DIR as filename -> Fixture map
pub fn load_fixtures_at(relative_dir: &str) -> BTreeMap<String, Fixture> {
  let fixtures_dir = get_crate_fixture_path(relative_dir);

  let mut result = BTreeMap::new();

  for entry in std::fs::read_dir(&fixtures_dir).unwrap_or_else(|_| {
    panic!(
      "failed to read fixtures directory: {}",
      fixtures_dir.display()
    )
  }) {
    let entry = entry.expect("failed to read directory entry");
    let path = entry.path();
    if path.is_file() {
      let filename = path.file_name().unwrap().to_string_lossy().to_string();
      let contents = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("failed to read fixture: {}", path.display()));
      result.insert(filename, Fixture { path, contents });
    }
  }

  result
}

fn load_vault_from_dir(vault: PathBuf, file_path: &str) -> (TypedownDatabase, Project, File) {
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let target_path = vault.join(file_path);

  let mut files = collect_vault_files(&vault, &mut db);

  let target_file = *files.entry(target_path.clone()).or_insert_with(|| {
    File::new(
      &mut db,
      FileHandle::Path(target_path.clone(), get_path_metadata(&target_path)),
    )
  });

  let contract_path = vault.join(".typedown/components.json");
  let contract_file = if contract_path.is_file() {
    Some(File::new(
      &mut db,
      FileHandle::Path(contract_path.clone(), get_path_metadata(&contract_path)),
    ))
  } else {
    None
  };

  let project = Project::new(&mut db, vault, files, contract_file);
  (db, project, target_file)
}

// Collect all vault files recursively (.td, config, assets)
fn collect_vault_files(dir: &Path, db: &mut TypedownDatabase) -> HashMap<PathBuf, File> {
  fn is_vault_file(path: &Path) -> bool {
    let name = path
      .file_name()
      .and_then(|name| name.to_str())
      .unwrap_or("");
    let is_asset = path
      .extension()
      .and_then(|extension| extension.to_str())
      .and_then(AssetKind::from_extension)
      .is_some();
    is_content_file(path) || is_asset || name == "typedown.yaml" || name == "typedown.yml"
  }

  fn walk(dir: &Path, db: &mut TypedownDatabase, files: &mut HashMap<PathBuf, File>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
      for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
          walk(&path, db, files);
        } else if is_vault_file(&path) {
          let file = File::new(db, FileHandle::Path(path.clone(), get_path_metadata(&path)));
          files.insert(path, file);
        }
      }
    }
  }

  let mut files = HashMap::default();
  walk(dir, db, &mut files);
  files
}

fn get_path_metadata(path: &Path) -> FileMetadata {
  let meta = fs::metadata(path).ok();
  let mtime = meta
    .as_ref()
    .and_then(|metadata| metadata.modified().ok())
    .unwrap_or(SystemTime::UNIX_EPOCH);
  let ctime = meta
    .as_ref()
    .and_then(|metadata| metadata.created().ok())
    .unwrap_or(mtime);
  FileMetadata { mtime, ctime }
}
