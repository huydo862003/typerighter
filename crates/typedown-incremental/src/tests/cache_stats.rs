use super::fixtures::fibonacci::*;
use super::fixtures::identity;
use crate::tests::fixtures::identity::IdInput;
use crate::{LRU_CAPACITY, SerializableQueryDatabase};
use identity::{Database as IdDb, InternedId, QueryStorage};

// Cache stats are deterministic across runs
#[test]
fn cache_stats_should_be_deterministic_across_identical_runs() {
  let make_stats = || {
    let db = Database {
      storage: QueryStorage::default(),
    };
    for number in 0..=5 {
      fibonacci(&db, FibInput::new(&db, number));
    }
    db.dump().stats()
  };

  let stats1 = make_stats();
  let stats2 = make_stats();
  assert_eq!(stats1, stats2, "stats should be identical across runs");
}

// Sanity check on fib(0..=5) cache size
#[test]
fn cache_stats_should_reflect_fibonacci_derived_and_interned_counts() {
  let db = Database {
    storage: QueryStorage::default(),
  };
  for number in 0..=5 {
    fibonacci(&db, FibInput::new(&db, number));
  }
  let stats = db.dump().stats();

  // fib(0)..fib(5) = 6 derived queries
  assert!(
    stats.derived_queries >= 6,
    "derived_queries={}",
    stats.derived_queries
  );
  // FibInput is interned, 6 entries
  assert!(stats.interned >= 6, "interned={}", stats.interned);
}

// Recompute count must be zero after roundtrip: cache reuse regression guard
#[test]
#[cfg(debug_assertions)]
fn cache_stats_should_report_no_recomputations_after_roundtrip() {
  let db1 = Database {
    storage: QueryStorage::default(),
  };
  for number in 0..=5 {
    fibonacci(&db1, FibInput::new(&db1, number));
  }

  let db2 = dump_and_reload(&db1, |storage| Database { storage });
  for number in 0..=5 {
    let input = find_entry(
      FibInput::iter(&db2),
      |input| input.n(&db2) == number,
      "FibInput",
    );
    fibonacci(&db2, input);
  }

  assert_eq!(
    db2.storage.total_recompute_count(),
    0,
    "no query must recompute after roundtrip"
  );
}

// Dump stats must not grow across a passthrough session (no new queries run)
#[test]
fn cache_stats_should_remain_identical_across_passthrough_session() {
  let db1 = Database {
    storage: QueryStorage::default(),
  };
  for number in 0..=5 {
    fibonacci(&db1, FibInput::new(&db1, number));
  }
  let stats1 = db1.dump().stats();

  // Session 2: passthrough, no new queries
  let db2 = dump_and_reload(&db1, |storage| Database { storage });
  let stats2 = db2.dump().stats();

  assert_eq!(
    stats1, stats2,
    "dump stats must not grow across a passthrough session"
  );
}

// Promoted entries from a previous session must not push dump size past LRU_CAPACITY
// The cap in promote_cached prevents unbounded growth across many passthrough sessions
#[test]
fn cache_stats_should_cap_promoted_derived_queries_at_lru_capacity() {
  // Session 1: compute LRU_CAPACITY + extra entries
  let db1 = IdDb {
    storage: QueryStorage::default(),
  };
  for index in 0..=(LRU_CAPACITY + 50) {
    identity::identity(&db1, IdInput::new(&db1, index));
  }

  // Session 2: load but access nothing, then dump
  let db2 = identity::dump_and_reload(&db1, |storage| IdDb { storage });
  let stats2 = db2.dump().stats();

  assert!(
    stats2.derived_queries <= LRU_CAPACITY,
    "carry-forward must not exceed LRU_CAPACITY: got {} derived queries",
    stats2.derived_queries
  );
}
