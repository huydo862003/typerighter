use std::path::PathBuf;
use std::sync::atomic::Ordering;

use tempfile::TempDir;
use typedown_incremental::{CacheSession, SerializableQueryDatabase};
use typedown_server::core::utils::fs::get_cache_dir;

use crate::server_simulation::run_diagnostics;
use crate::utils::{setup_db_fresh, setup_project};

pub fn run_session1_dump() -> (TempDir, PathBuf, PathBuf, usize) {
  let (tmp, project_dir) = setup_project();
  let cache_dir = get_cache_dir(&project_dir);

  let db = setup_db_fresh(&project_dir);
  run_diagnostics(&db);

  let fresh_count = db.storage.total_recompute_count();
  let serialized = db.dump();
  let (session, _) = CacheSession::open(&cache_dir).unwrap();
  let revision = db.storage.revision.load(Ordering::Acquire) as u64;
  session.finalize(&serialized, revision).unwrap();

  (tmp, project_dir, cache_dir, fresh_count)
}
