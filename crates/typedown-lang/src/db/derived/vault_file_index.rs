use std::collections::BTreeMap;

use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use crate::db::TypedownDatabase;
use crate::db::derived::get_vault_config::get_vault_config;
use crate::db::types::{File, Project};
use crate::db::utils::strip_content_extension;

/// Per-project file lookup index, built once and memoized
/// Enables O(log n) wiki link resolution instead of scanning all vault files
#[query_derived(TypedownDatabase)]
pub struct VaultFileIndex<'db> {
  /// exact stem -> shallowest-path file
  pub stems: BTreeMap<IStr, File>,
  /// lowercase stem -> shallowest-path file (for case-insensitive fallback)
  pub lowercase_stems: BTreeMap<IStr, File>,
  /// vault-relative path without extension (forward slashes) -> file
  pub vault_paths: BTreeMap<IStr, File>,
}

#[query_derived(TypedownDatabase)]
pub fn vault_file_index<'db>(db: &'db TypedownDatabase, project: Project) -> VaultFileIndex<'db> {
  let config = get_vault_config(db, project);
  let root_dir = config.value(db).root_dir.clone();

  // Track depth alongside file so we can keep the shallowest match
  let mut stems: BTreeMap<IStr, (usize, File)> = BTreeMap::new();
  let mut lowercase_stems: BTreeMap<IStr, (usize, File)> = BTreeMap::new();
  let mut vault_paths: BTreeMap<IStr, File> = BTreeMap::new();

  for (path, file) in project.value(db).files.iter() {
    if !path.starts_with(&*root_dir) {
      continue;
    }
    let depth = path.components().count();

    if let Some(stem) = path.file_stem().and_then(|os| os.to_str()) {
      let keep_shallowest = |map: &mut BTreeMap<IStr, (usize, File)>, key: IStr| {
        let entry = map.entry(key).or_insert((depth, *file));
        if depth < entry.0 {
          *entry = (depth, *file);
        }
      };
      keep_shallowest(&mut stems, IStr::new(stem));
      keep_shallowest(&mut lowercase_stems, IStr::new(&stem.to_lowercase()));
    }

    if let Ok(relative) = path.strip_prefix(&*root_dir) {
      let key = strip_content_extension(&relative.to_string_lossy().replace('\\', "/")).to_string();
      vault_paths.insert(IStr::new(&key), *file);
    }
  }

  let discard_depth = |map: BTreeMap<IStr, (usize, File)>| -> BTreeMap<IStr, File> {
    map
      .into_iter()
      .map(|(key, (_, file))| (key, file))
      .collect()
  };

  VaultFileIndex::new(
    db,
    discard_depth(stems),
    discard_depth(lowercase_stems),
    vault_paths,
  )
}
