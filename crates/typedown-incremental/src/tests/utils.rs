use std::cell::RefCell;

use crate::{QueryStorage, query_db, query_derived, query_input, query_interned};

thread_local! {
  static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn log_event(message: impl Into<String>) {
  LOG.with(|log| log.borrow_mut().push(message.into()));
}

pub fn take_log() -> Vec<String> {
  LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
}

#[query_db]
pub struct TestDb {
  pub storage: QueryStorage<TestDb>,
}

pub fn make_db() -> TestDb {
  TestDb {
    storage: QueryStorage::new(),
  }
}

#[query_input(TestDb)]
pub struct Settings {
  count: usize,
  label: String,
}

#[query_input(TestDb)]
pub struct VersionConfig {
  version: usize,
}

#[query_input(TestDb)]
pub struct RangeConfig {
  count: usize,
}

#[query_interned(TestDb)]
pub struct Symbol {
  name: String,
}

#[query_derived(TestDb)]
pub fn fib<'db>(db: &'db TestDb, n: usize) -> usize {
  log_event(format!("computing fib({n}).get()"));
  if n < 2 {
    n
  } else {
    fib(db, n - 1).get() + fib(db, n - 2).get()
  }
}

#[query_derived(TestDb)]
pub fn versioned_result<'db>(db: &'db TestDb, config: VersionConfig) -> usize {
  log_event("executing versioned_result");
  config.value(db).version
}

#[query_derived(TestDb)]
pub fn downstream_of_versioned<'db>(db: &'db TestDb, config: VersionConfig) -> usize {
  let version = versioned_result(db, config).get();
  log_event("executing downstream_of_versioned");
  version + 1000
}

#[query_derived(TestDb)]
pub fn parity_of_version<'db>(db: &'db TestDb, config: VersionConfig) -> usize {
  log_event("executing parity_of_version");
  config.value(db).version % 2
}

#[query_derived(TestDb)]
pub fn downstream_of_parity<'db>(db: &'db TestDb, config: VersionConfig) -> usize {
  let parity = parity_of_version(db, config).get();
  log_event("executing downstream_of_parity");
  parity + 1000
}
