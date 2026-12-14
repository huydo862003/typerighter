use super::utils::make_db;
use crate::QueryStorage;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use typedown_incremental_macros::{query_db, query_input};

#[query_db]
struct Database {
  storage: QueryStorage,
}

impl From<QueryStorage> for Database {
  fn from(storage: QueryStorage) -> Self {
    Self { storage }
  }
}

#[query_input]
struct ProgramFile {
  path: PathBuf,
  source: String,
}

/* initial value */

#[test]
// fields hold values passed to new()
fn input_should_hold_correct_value_after_init() {
  let db: Database = make_db();
  let input = ProgramFile::new(&db, PathBuf::from("/src/main.td"), String::from("hello"));
  assert_eq!(input.path(&db), PathBuf::from("/src/main.td"));
  assert_eq!(input.source(&db), "hello");
}

#[test]
// creating an input does not bump the storage revision
fn input_init_should_not_bump_revision() {
  let db: Database = make_db();
  let revision_before = db.storage.revision.load(Ordering::Acquire);
  ProgramFile::new(&db, PathBuf::from("/src/main.td"), String::from("hello"));
  let revision_after = db.storage.revision.load(Ordering::Acquire);
  assert_eq!(revision_before, revision_after);
}

/* mutation */

#[test]
// setting a new value bumps revision and updates the field
fn input_should_bump_revision_when_set_to_new_value() {
  let mut db: Database = make_db();
  let input = ProgramFile::new(&db, PathBuf::from("/src/main.td"), String::from("hello"));
  let revision_before = db.storage.revision.load(Ordering::Acquire);
  input.set_source(&mut db, String::from("world"));
  let revision_after = db.storage.revision.load(Ordering::Acquire);
  assert_eq!(input.source(&db), "world");
  assert!(revision_after > revision_before);
}

#[test]
// setting the same value does not bump the revision
fn input_should_not_bump_revision_when_set_to_same_value() {
  let mut db: Database = make_db();
  let input = ProgramFile::new(&db, PathBuf::from("/src/main.td"), String::from("hello"));
  let revision_before = db.storage.revision.load(Ordering::Acquire);
  input.set_source(&mut db, String::from("hello"));
  let revision_after = db.storage.revision.load(Ordering::Acquire);
  assert_eq!(revision_before, revision_after);
}
