use std::sync::atomic::Ordering;

use tempfile::TempDir;
use typedown_incremental::{CacheSession, SerializableQueryDatabase};

use crate::server_simulation::run_diagnostics;
use crate::utils::{setup_db_fresh, setup_project};

#[test]
fn crash_recovery_should_clean_working_directory_and_load_finalized_cache() {
  let tmp = TempDir::new().unwrap();
  let cache_dir = tmp.path().join("cache");

  let (_project_tmp, project_dir) = setup_project();

  let db = setup_db_fresh(&project_dir);
  run_diagnostics(&db);
  let serialized = db.dump();
  let (session, _) = CacheSession::open(&cache_dir).unwrap();
  let revision = db.storage.revision.load(Ordering::Acquire) as u64;
  session.finalize(&serialized, revision).unwrap();

  let crashed = cache_dir.join("s-9999999999999-crashed01-working");
  std::fs::create_dir_all(&crashed).unwrap();
  std::fs::write(crashed.join("lock"), b"").unwrap();
  std::fs::write(crashed.join("dep-graph.bin"), b"partial").unwrap();

  let (_session, data) = CacheSession::open(&cache_dir).unwrap();

  assert!(
    !crashed.exists(),
    "crashed working directory should be cleaned up"
  );
  assert!(
    data.is_some(),
    "finalized cache should still be loadable after crash cleanup"
  );
}
