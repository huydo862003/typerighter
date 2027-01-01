use rustc_hash::FxHashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

use ropey::Rope;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::types::Project;

pub struct Analysis {
  pub(crate) db: Arc<TypedownDatabase>,
  pub(crate) project: Project,
  pub(crate) scheme_map: Arc<FxHashMap<PathBuf, String>>,
  pub(crate) open_files: Arc<FxHashMap<PathBuf, Rope>>,
  snapshot_counter: Arc<(Mutex<usize>, Condvar)>,
}

impl Analysis {
  pub(crate) fn new(
    db: Arc<TypedownDatabase>,
    project: Project,
    scheme_map: Arc<FxHashMap<PathBuf, String>>,
    open_files: Arc<FxHashMap<PathBuf, Rope>>,
    snapshot_counter: Arc<(Mutex<usize>, Condvar)>,
  ) -> Self {
    Self {
      db,
      project,
      scheme_map,
      open_files,
      snapshot_counter,
    }
  }

  /// Get the rope for a file: from the editor buffer if open, otherwise read from disk
  pub fn file_rope(&self, path: &Path) -> Option<Rope> {
    if let Some(rope) = self.open_files.get(path) {
      return Some(rope.clone());
    }
    let files = self.project.value(&self.db).files.clone();
    let file = files.get(path)?;
    let content = file.value(&self.db).handle.clone().read_to_string().ok()?;
    Some(Rope::from(content))
  }
}

impl Drop for Analysis {
  fn drop(&mut self) {
    *self.snapshot_counter.0.lock().unwrap() -= 1;
    self.snapshot_counter.1.notify_all();
  }
}
