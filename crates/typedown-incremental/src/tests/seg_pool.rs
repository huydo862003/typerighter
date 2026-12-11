use std::sync::atomic::{AtomicUsize, Ordering};

use crate::SegPool;

static DROP_COUNT: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, PartialEq, Eq, Hash)]
struct DropCounter(usize);

impl Drop for DropCounter {
  fn drop(&mut self) {
    DROP_COUNT.fetch_add(1, Ordering::Relaxed);
  }
}

#[test]
fn seg_pool_slot_reuse_does_not_double_drop() {
  DROP_COUNT.store(0, Ordering::Relaxed);
  let mut pool: SegPool<DropCounter> = SegPool::new();

  let index = pool.push(DropCounter(1));
  assert_eq!(DROP_COUNT.load(Ordering::Relaxed), 0, "no drops yet");

  // Prune: drops the value once via drop_in_place
  pool.prune(std::iter::once(index.index()));
  assert_eq!(DROP_COUNT.load(Ordering::Relaxed), 1, "dropped once during prune");

  // Reuse the slot: should NOT drop again (would be double-drop)
  let _new_index = pool.push(DropCounter(2));
  assert_eq!(DROP_COUNT.load(Ordering::Relaxed), 1, "no extra drop during slot reuse");
}

#[test]
fn seg_pool_get_returns_none_after_prune() {
  let mut pool: SegPool<DropCounter> = SegPool::new();
  let index = pool.push(DropCounter(42));
  assert!(pool.get(index).is_some());

  pool.prune(std::iter::once(index.index()));
  assert!(pool.get(index).is_none(), "stale TaggedIndex should return None after prune");
}

#[test]
fn seg_pool_reused_slot_has_correct_value() {
  let mut pool: SegPool<DropCounter> = SegPool::new();
  let old_index = pool.push(DropCounter(1));
  pool.prune(std::iter::once(old_index.index()));

  let new_index = pool.push(DropCounter(99));
  // The reused slot's index should match the pruned slot's index
  assert_eq!(new_index.index(), old_index.index(), "slot index should be reused");
  // The new TaggedIndex should work correctly
  let val = pool.get(new_index).expect("new slot should be accessible");
  assert_eq!(val.0, 99);
  // The old TaggedIndex should be stale (different generation)
  assert!(pool.get(old_index).is_none(), "old TaggedIndex should be stale");
}

#[test]
fn seg_pool_append_path_works_when_free_list_empty() {
  let pool: SegPool<DropCounter> = SegPool::new();
  let index_a = pool.push(DropCounter(1));
  let index_b = pool.push(DropCounter(2));
  assert_ne!(index_a.index(), index_b.index(), "distinct slots");
  assert_eq!(pool.get(index_a).unwrap().0, 1);
  assert_eq!(pool.get(index_b).unwrap().0, 2);
}
