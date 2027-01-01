use crate::{QueryStorage, query_db, query_derived};
use std::sync::atomic::{AtomicUsize, Ordering};

#[query_db]
struct MethodDb {
  storage: QueryStorage<Self>,
  calls: AtomicUsize,
}

impl MethodDb {
  fn new() -> Self {
    Self {
      storage: QueryStorage::new(),
      calls: AtomicUsize::new(0),
    }
  }
}

#[derive(Clone, Eq, PartialEq, Hash)]
struct Multiplier {
  factor: u32,
}

#[query_derived(MethodDb)]
impl Multiplier {
  #[query_derived]
  fn multiply<'db>(self, db: &'db MethodDb, x: u32) -> u32 {
    db.calls.fetch_add(1, Ordering::Relaxed);
    self.factor * x
  }

  #[query_derived]
  fn multiply_ref<'db>(&self, db: &'db MethodDb, x: u32) -> u32 {
    db.calls.fetch_add(1, Ordering::Relaxed);
    self.factor * x
  }
}

#[test]
fn query_derived_on_method_caches_and_returns() {
  let db = MethodDb::new();
  let m = Multiplier { factor: 6 };

  assert_eq!(m.clone().multiply(&db, 7), 42);
  assert_eq!(db.calls.load(Ordering::Relaxed), 1);

  // Cache hit
  assert_eq!(m.clone().multiply(&db, 7), 42);
  assert_eq!(db.calls.load(Ordering::Relaxed), 1);

  // Different arg -> cache miss
  assert_eq!(m.multiply_ref(&db, 3), 18);
  assert_eq!(db.calls.load(Ordering::Relaxed), 2);
}
