use std::fmt;
#[cfg(feature = "session")]
use std::path::Path;
use std::sync::Arc;

#[cfg(feature = "session")]
use super::fixtures::identity::Database as IdentityDatabase;
#[cfg(feature = "session")]
use crate::CacheSession;
use crate::{QueryStorage, SerializableQueryDatabase};

pub fn make_db<DB: From<QueryStorage>>() -> DB {
  DB::from(QueryStorage::default())
}

#[cfg(feature = "session")]
pub fn open_session(dir: &Path) -> (CacheSession, Option<IdentityDatabase>) {
  let (session, serialized) = CacheSession::open(dir).expect("open failed");
  let db = serialized.map(|serialized_entry| {
    let storage = QueryStorage::from_serialized(serialized_entry);
    IdentityDatabase::from(Arc::try_unwrap(storage).unwrap_or_else(|arc| (*arc).clone()))
  });
  (session, db)
}

#[cfg(feature = "session")]
pub fn finalize<DB: SerializableQueryDatabase>(session: CacheSession, db: &DB) {
  let serialized = db.dump();
  let revision = serialized.dep_graph.header.revision;
  session
    .finalize(&serialized, revision)
    .expect("finalize failed");
}

pub fn dump_and_reload<DB: SerializableQueryDatabase>(
  db: &DB,
  make_db: impl FnOnce(QueryStorage) -> DB,
) -> DB {
  let serialized = db.dump();
  let storage = QueryStorage::from_serialized(serialized);
  make_db(Arc::try_unwrap(storage).unwrap_or_else(|arc| (*arc).clone()))
}

pub fn find_entry<T>(
  iter: impl IntoIterator<Item = T>,
  predicate: impl Fn(&T) -> bool,
  label: impl fmt::Display,
) -> T {
  iter
    .into_iter()
    .find(predicate)
    .unwrap_or_else(|| panic!("{} not found", label))
}
