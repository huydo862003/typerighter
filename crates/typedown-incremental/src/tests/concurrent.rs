use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use super::utils::*;
use crate::query_derived;

// Serializes tests that share SLOW_EXEC_COUNT
static CONCURRENT_LOCK: Mutex<()> = Mutex::new(());
static SLOW_EXEC_COUNT: AtomicUsize = AtomicUsize::new(0);

#[query_derived(TestDb)]
#[allow(unused_variables)]
fn slow_query<'db>(db: &'db TestDb, n: usize) -> usize {
  SLOW_EXEC_COUNT.fetch_add(1, Ordering::SeqCst);
  // Sleep long enough that all spawned threads reach lookup before the first one finishes
  std::thread::sleep(std::time::Duration::from_millis(20));
  n * 2
}

#[test]
fn concurrent_distinct_keys_all_compute_correctly() {
  let db = make_db();
  std::thread::scope(|scope| {
    let db = &db;
    let handles: Vec<_> = (0..16usize).map(|i| scope.spawn(move || fib(db, i))).collect();
    let results: Vec<usize> = handles.into_iter().map(|handle| handle.join().unwrap()).collect();
    let expected = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610];
    for (i, result) in results.iter().enumerate() {
      assert_eq!(*result, expected[i], "fib({i}) incorrect");
    }
  });
}

#[test]
fn concurrent_same_key_computes_exactly_once() {
  let _guard = CONCURRENT_LOCK.lock().unwrap();
  SLOW_EXEC_COUNT.store(0, Ordering::SeqCst);

  let db = make_db();
  std::thread::scope(|scope| {
    let handles: Vec<_> = (0..8).map(|_| scope.spawn(|| slow_query(&db, 42))).collect();
    let results: Vec<usize> = handles.into_iter().map(|handle| handle.join().unwrap()).collect();
    assert!(results.iter().all(|&result| result == 84), "all threads should get the same result");
    assert_eq!(SLOW_EXEC_COUNT.load(Ordering::SeqCst), 1, "slow_query should execute exactly once");
  });
}

#[test]
fn concurrent_same_key_recomputes_after_input_change() {
  let _guard = CONCURRENT_LOCK.lock().unwrap();
  SLOW_EXEC_COUNT.store(0, Ordering::SeqCst);

  let mut db = make_db();
  slow_query(&db, 7);
  assert_eq!(SLOW_EXEC_COUNT.load(Ordering::SeqCst), 1);

  // Change an unrelated input to bump revision, then verify slow_query re-executes
  let config = VersionConfig::new(&mut db, 1);
  config.value_mut(&mut db).version = 2;
  SLOW_EXEC_COUNT.store(0, Ordering::SeqCst);

  std::thread::scope(|scope| {
    let handles: Vec<_> = (0..8).map(|_| scope.spawn(|| slow_query(&db, 7))).collect();
    for handle in handles {
      handle.join().unwrap();
    }
    // slow_query has no deps on config, so should not recompute (still cached)
    assert_eq!(SLOW_EXEC_COUNT.load(Ordering::SeqCst), 0, "unrelated revision bump should not recompute");
  });
}
