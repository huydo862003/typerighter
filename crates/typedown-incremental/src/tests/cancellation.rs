use crate::{Cancelled, QueryStorage, query_db, query_derived};

#[query_db]
pub struct CancelDb {
  pub storage: QueryStorage<CancelDb>,
}

fn make_cancel_db() -> CancelDb {
  CancelDb {
    storage: QueryStorage::new(),
  }
}

#[query_derived(CancelDb)]
pub fn long_running<'db>(db: &'db CancelDb) -> usize {
  db.storage.check_cancelled();
  42
}

#[test]
fn check_cancelled_should_not_panic_before_cancel() {
  let db = make_cancel_db();
  assert_eq!(long_running(&db).get(), 42);
}

#[test]
fn check_cancelled_should_panic_after_cancel() {
  let db = make_cancel_db();
  db.storage.cancel();
  let result = Cancelled::catch(std::panic::AssertUnwindSafe(|| long_running(&db).get()));
  assert!(result.is_err());
}

#[test]
fn advance_revision_should_clear_cancelled_flag() {
  let mut db = make_cancel_db();
  db.storage.cancel();
  db.storage.advance_revision();
  // should not panic now that cancellation was cleared
  assert_eq!(long_running(&db).get(), 42);
}
