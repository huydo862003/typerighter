use std::hash::Hash;
use std::marker::PhantomData;
use std::panic;

use crate::{
  DependencyId, QueryCycle, QueryDatabase, QueryJar, QueryJarEntryLookup, Revision, TaggedIndex,
};

#[must_use = "query not executed - call .get() or .spawn_task()"]
pub struct QueryHandle<'db, DB, K, StoredV, V> {
  db: &'db DB,
  key: K,
  jar_offset: usize,
  execute: fn(&'db DB, K) -> StoredV,
  from_stored: fn(StoredV) -> V,
  _marker: PhantomData<StoredV>,
}

impl<'db, DB, K, StoredV, V> QueryHandle<'db, DB, K, StoredV, V>
where
  DB: QueryDatabase,
  K: Clone + Eq + Hash + Send + Sync + 'static,
  StoredV: Clone + PartialEq + Send + Sync + 'static,
{
  #[inline]
  pub fn new(
    db: &'db DB,
    key: K,
    jar_offset: usize,
    execute: fn(&'db DB, K) -> StoredV,
    from_stored: fn(StoredV) -> V,
  ) -> Self {
    Self {
      db,
      key,
      jar_offset,
      execute,
      from_stored,
      _marker: PhantomData,
    }
  }

  #[inline(always)]
  fn get_jar(db: &'db DB, jar_offset: usize) -> &'db QueryJar<K, StoredV> {
    let storage = db.storage();
    // SAFETY: jar_offset was computed by QueryStorage::new() for QueryJar<K, StoredV>
    unsafe {
      &*storage
        .as_jar_ptr()
        .add(jar_offset)
        .cast::<QueryJar<K, StoredV>>()
    }
  }

  /// Execute the query inline on the calling thread without constructing a handle.
  #[inline]
  pub fn execute_get(
    db: &'db DB,
    key: K,
    jar_offset: usize,
    execute: fn(&'db DB, K) -> StoredV,
    from_stored: fn(StoredV) -> V,
  ) -> V {
    let jar = Self::get_jar(db, jar_offset);
    let current_revision = db.storage().revision();

    let green_check_dependency = |dep: &DependencyId, recorded_changed_at: Revision| -> bool {
      db.storage()
        .green_check_dependency(db, dep, recorded_changed_at)
    };

    loop {
      match jar.lookup(&key, current_revision, &green_check_dependency) {
        QueryJarEntryLookup::Computed(value, entry_index, changed_at) => {
          db.storage().record_dependency(
            DependencyId {
              jar_offset: jar_offset as u32,
              index: TaggedIndex::new(entry_index),
            },
            changed_at,
          );
          return from_stored(value);
        }
        QueryJarEntryLookup::Claimed(claimed) => {
          let entry_index = claimed.entry_index();
          let guard = db.storage().begin_query(DependencyId {
            jar_offset: jar_offset as u32,
            index: TaggedIndex::new(entry_index),
          });
          let stored_value = execute(db, key.clone());
          let dependencies = guard.complete();
          let changed_at = claimed.complete(stored_value.clone(), dependencies, current_revision);
          db.storage().record_dependency(
            DependencyId {
              jar_offset: jar_offset as u32,
              index: TaggedIndex::new(entry_index),
            },
            changed_at,
          );
          return from_stored(stored_value);
        }
        QueryJarEntryLookup::Waiting(waiting_index) => {
          let dependency = DependencyId {
            jar_offset: jar_offset as u32,
            index: TaggedIndex::new(waiting_index),
          };
          if db.storage().is_query_active(dependency) {
            panic::panic_any(QueryCycle {
              jar_offset: jar_offset as u32,
              entry_index: waiting_index,
            });
          }
          db.storage().yield_for_query(dependency);
        }
      }
    }
  }

  /// Execute the query inline on the calling thread.
  #[inline]
  pub fn get(self) -> V {
    Self::execute_get(
      self.db,
      self.key,
      self.jar_offset,
      self.execute,
      self.from_stored,
    )
  }

  /// Offload to rayon worker if uncached, calling thread does work-stealing.
  #[inline]
  pub fn spawn_task(self) -> V
  where
    DB: Sync,
  {
    let db = self.db;
    let jar_offset = self.jar_offset;
    let jar = Self::get_jar(db, jar_offset);
    let current_revision = db.storage().revision();
    let key = self.key;
    let execute = self.execute;
    let from_stored = self.from_stored;

    let green_check_dependency = |dep: &DependencyId, recorded_changed_at: Revision| -> bool {
      db.storage()
        .green_check_dependency(db, dep, recorded_changed_at)
    };

    loop {
      match jar.lookup(&key, current_revision, &green_check_dependency) {
        QueryJarEntryLookup::Computed(value, entry_index, changed_at) => {
          db.storage().record_dependency(
            DependencyId {
              jar_offset: jar_offset as u32,
              index: TaggedIndex::new(entry_index),
            },
            changed_at,
          );
          return from_stored(value);
        }
        QueryJarEntryLookup::Claimed(claimed) => {
          let entry_index = claimed.entry_index();
          let dep = DependencyId {
            jar_offset: jar_offset as u32,
            index: TaggedIndex::new(entry_index),
          };
          let key_clone = key.clone();
          crate::tasks::in_place_scope(|scope| {
            scope.spawn(move |_| {
              let guard = db.storage().begin_query(dep);
              let stored = execute(db, key_clone);
              let dependencies = guard.complete();
              claimed.complete(stored, dependencies, current_revision);
            });
          });
        }
        QueryJarEntryLookup::Waiting(waiting_index) => {
          let dependency = DependencyId {
            jar_offset: jar_offset as u32,
            index: TaggedIndex::new(waiting_index),
          };
          if db.storage().is_query_active(dependency) {
            panic::panic_any(QueryCycle {
              jar_offset: jar_offset as u32,
              entry_index: waiting_index,
            });
          }
          db.storage().yield_for_query(dependency);
        }
      }
    }
  }
}
