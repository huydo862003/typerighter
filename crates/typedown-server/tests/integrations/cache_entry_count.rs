use super::utils::{dump_stats, setup_project};

// Catch abnormal cache growth
#[test]
fn cache_entry_counts_should_stay_within_expected_bounds() {
  let (_tmp, project_dir) = setup_project();
  let stats = dump_stats(&project_dir);

  // Baseline: ~2198 queries, ~5109 fields, ~43 inputs, ~50 interned, ~2449 blobs
  assert!(
    stats.input_fields > 0 && stats.input_fields < 100,
    "input_fields={}",
    stats.input_fields
  );
  assert!(
    stats.derived_queries > 0 && stats.derived_queries < 3000,
    "derived_queries={}",
    stats.derived_queries
  );
  assert!(
    stats.derived_fields > 0 && stats.derived_fields < 8000,
    "derived_fields={}",
    stats.derived_fields
  );
  assert!(
    stats.interned > 0 && stats.interned < 400,
    "interned={}",
    stats.interned
  );
  assert!(
    stats.intern_blobs > 0 && stats.intern_blobs < 5000,
    "intern_blobs={}",
    stats.intern_blobs
  );
}

// Cache counts must be deterministic across runs
#[test]
fn cache_entry_counts_should_be_deterministic_across_runs() {
  let stats1 = {
    let (_tmp, dir) = setup_project();
    dump_stats(&dir)
  };

  let stats2 = {
    let (_tmp, dir) = setup_project();
    dump_stats(&dir)
  };

  assert_eq!(
    stats1, stats2,
    "cache stats should be identical across runs"
  );
}
