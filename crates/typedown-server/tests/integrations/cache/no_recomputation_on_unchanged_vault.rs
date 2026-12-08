use std::path::PathBuf;

use super::utils::run_session1_dump;
use crate::server_simulation::run_diagnostics;
use crate::utils::{run_child_test, setup_db_cached};

#[test]
fn cache_roundtrip_should_skip_recomputation_on_unchanged_vault() {
  if std::env::var("SESSION").as_deref() == Ok("2") {
    let project_dir = PathBuf::from(std::env::var("PROJECT").unwrap());
    let cache_dir = PathBuf::from(std::env::var("CACHE").unwrap());

    let db = setup_db_cached(&cache_dir, &project_dir);
    run_diagnostics(&db);

    let stats = db.storage.ingredient_stats();
    let hashed_recomputes: usize = stats
      .iter()
      .filter(|stat| !stat.no_hash)
      .map(|stat| stat.recompute_count)
      .sum();
    assert_eq!(
      hashed_recomputes, 0,
      "hashed queries should have zero recomputations on unchanged vault"
    );
    return;
  }

  let (_tmp, project_dir, cache_dir, _) = run_session1_dump();

  run_child_test(
    "cache::no_recomputation_on_unchanged_vault::cache_roundtrip_should_skip_recomputation_on_unchanged_vault",
    &[
      ("SESSION", "2"),
      ("PROJECT", project_dir.to_str().unwrap()),
      ("CACHE", cache_dir.to_str().unwrap()),
    ],
  );
}
