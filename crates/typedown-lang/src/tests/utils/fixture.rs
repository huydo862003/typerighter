//! Fixture loading and factory helpers for tests

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use typedown_incremental::query_derived;
use typedown_types::either::Either;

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
  Project::new(db, PathBuf::from("/test"), HashMap::new(), None)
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
  let project = Project::new(db, PathBuf::new(), HashMap::new(), None);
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

// Load a vault fixture collocated with the calling source file
// Pass file!() as caller_file (workspace-relative), then the vault subdirectory and target file path
pub fn load_local_vault(
  caller_file: &str,
  vault: &str,
  file_path: &str,
) -> (TypedownDatabase, Project, File) {
  load_relative_vault(caller_file, &format!("fixtures/{vault}"), file_path)
}

// Load a vault relative to the calling source file - pass file!(), vault dir name, and target file
pub fn load_relative_vault(
  caller_file: &str,
  vault: &str,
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
    .join(vault);
  load_vault_from_dir(vault_dir, file_path)
}

// Factory functions for creating derived structs in test query context

// Wrap a string value in a tracked TdStringObj
#[query_derived(TypedownDatabase)]
pub fn make_string_obj<'db>(db: &'db TypedownDatabase, value: String) -> TdStringObj<'db> {
  TdStringObj::new(db, value)
}

// Wrap a number value in a tracked TdNumberObj
#[query_derived(TypedownDatabase)]
pub fn make_number_obj<'db>(db: &'db TypedownDatabase, value: u64) -> TdNumberObj<'db> {
  TdNumberObj::new(db, f64::from_bits(value))
}

// Wrap a bool value in a tracked TdBoolObj
#[query_derived(TypedownDatabase)]
pub fn make_bool_obj<'db>(db: &'db TypedownDatabase, value: bool) -> TdBoolObj<'db> {
  TdBoolObj::new(db, value)
}

// Wrap a LaTeX string in a tracked TdMathObj
#[query_derived(TypedownDatabase)]
pub fn make_math_obj<'db>(db: &'db TypedownDatabase, value: String) -> TdMathObj<'db> {
  TdMathObj::new(db, value)
}

// Wrap a datetime string in a tracked TdDateTimeObj
#[query_derived(TypedownDatabase)]
pub fn make_datetime_obj<'db>(db: &'db TypedownDatabase, value: String) -> TdDateTimeObj<'db> {
  TdDateTimeObj::new(db, value)
}

// Wrap a date string in a tracked TdDateObj
#[query_derived(TypedownDatabase)]
pub fn make_date_obj<'db>(db: &'db TypedownDatabase, value: String) -> TdDateObj<'db> {
  TdDateObj::new(db, value)
}

// Wrap a time string in a tracked TdTimeObj
#[query_derived(TypedownDatabase)]
pub fn make_time_obj<'db>(db: &'db TypedownDatabase, value: String) -> TdTimeObj<'db> {
  TdTimeObj::new(db, value)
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

// Create a tracked TdListObj from items
#[query_derived(TypedownDatabase)]
pub fn make_list_obj<'db>(
  db: &'db TypedownDatabase,
  items: Vec<Either<ProjectRedNode, TdObjEnum<'db>>>,
) -> TdListObj<'db> {
  TdListObj::new(db, items)
}

// Create a tracked TdDictObj from key-value pairs
#[query_derived(TypedownDatabase)]
pub fn make_dict_obj<'db>(
  db: &'db TypedownDatabase,
  entries: Vec<(String, Either<ProjectRedNode, TdObjEnum<'db>>)>,
) -> TdDictObj<'db> {
  TdDictObj::new(db, entries.into_iter().collect())
}

// Create a tracked TdProductObj from typed fields
#[query_derived(TypedownDatabase)]
pub fn make_product_obj<'db>(
  db: &'db TypedownDatabase,
  product_typ: TdTypEnum<'db>,
  file_symbol: Option<Symbol>,
  fields: Vec<(String, Either<ProjectRedNode, TdObjEnum<'db>>)>,
) -> TdProductObj<'db> {
  TdProductObj::new(
    db,
    product_typ,
    file_symbol,
    BTreeMap::new(),
    fields.into_iter().collect(),
  )
}

// Create a tracked TdProductTyp from named fields
#[query_derived(TypedownDatabase)]
pub fn make_product_typ<'db>(
  db: &'db TypedownDatabase,
  name: Option<String>,
  fields: Vec<(String, LazyTyp<'db>)>,
) -> TdProductTyp<'db> {
  TdProductTyp::new(db, name, fields.into_iter().collect())
}

pub struct Fixture {
  pub path: PathBuf,
  pub contents: String,
}

// Resolve a path relative to CARGO_MANIFEST_DIR (for collocated test fixtures)
pub fn get_crate_fixture_path(relative_dir: &str) -> PathBuf {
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

// Create a db + project + file from a shared vault under tests/fixtures/
pub fn load_vault_fixture(
  vault_subdir: &str,
  file_path: &str,
) -> (TypedownDatabase, Project, File) {
  let vault = Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("tests/fixtures")
    .join(vault_subdir);
  load_vault_from_dir(vault, file_path)
}

// Create a db + project + file from a collocated vault relative to CARGO_MANIFEST_DIR
pub fn load_vault_fixture_at(
  relative_dir: &str,
  file_path: &str,
) -> (TypedownDatabase, Project, File) {
  load_vault_from_dir(get_crate_fixture_path(relative_dir), file_path)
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

  let mut files = HashMap::new();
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
