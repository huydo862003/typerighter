use crate::{QueryCycle, QueryStorage, query_db, query_derived};

#[query_db]
pub struct CycleDb {
  pub storage: QueryStorage<CycleDb>,
}

fn make_cycle_db() -> CycleDb {
  CycleDb {
    storage: QueryStorage::new(),
  }
}

// mutual cycle: ping calls pong, pong calls ping
#[query_derived(CycleDb)]
pub fn ping<'db>(db: &'db CycleDb) -> usize {
  pong(db).get()
}

#[query_derived(CycleDb)]
pub fn pong<'db>(db: &'db CycleDb) -> usize {
  ping(db).get()
}

// self-referential cycle
#[query_derived(CycleDb)]
pub fn self_cycle<'db>(db: &'db CycleDb) -> usize {
  self_cycle(db).get()
}

#[test]
#[should_panic]
fn query_cycle_should_panic_with_query_cycle_payload() {
  let db = make_cycle_db();
  let result = std::panic::catch_unwind(|| ping(&db).get());
  let payload = result.unwrap_err();
  assert!(
    payload.is::<QueryCycle>(),
    "expected QueryCycle panic payload"
  );
  std::panic::resume_unwind(payload);
}

#[test]
#[should_panic]
fn self_referential_query_should_panic() {
  let db = make_cycle_db();
  self_cycle(&db).get();
}
