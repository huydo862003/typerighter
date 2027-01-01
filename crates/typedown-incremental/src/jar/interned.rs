use std::borrow::Cow;
use std::hash::Hash;

use typedown_types::DashMap;

use crate::core::SegPool;
use crate::core::TaggedIndex;

/// Jar for interned values, deduplicates via dashmap
/// Values are stored once in the pool; the map key borrows from the pool via Cow
pub struct InternedJar<F: Clone + Hash + PartialEq + Eq + 'static> {
  pool: SegPool<F>,
  // Cow::Borrowed points into pool entries (stable addresses from boxcar)
  map: DashMap<Cow<'static, F>, TaggedIndex>,
}

// SAFETY: pool entries have stable addresses (boxcar never moves them),
// so the Cow::Borrowed keys in the map remain valid
unsafe impl<F: Clone + Hash + PartialEq + Eq + 'static + Send + Sync> Send for InternedJar<F> {}
unsafe impl<F: Clone + Hash + PartialEq + Eq + 'static + Send + Sync> Sync for InternedJar<F> {}

impl<F: Clone + Hash + PartialEq + Eq + 'static> InternedJar<F> {
  #[inline]
  pub fn new() -> Self {
    Self {
      pool: SegPool::new(),
      map: DashMap::default(),
    }
  }

  /// Intern a value, returning an existing index if already present
  #[inline]
  pub fn intern(&self, value: F) -> TaggedIndex {
    // Fast path: read-only check avoids write lock (Cow<F>: Borrow<F>)
    if let Some(entry) = self.map.get(&value) {
      let tagged_index = *entry.value();
      if self.pool.get(tagged_index).is_some() {
        return tagged_index;
      }
    }

    // Push to pool first to get a stable reference for the Cow key
    let tagged_index = self.pool.push(value);
    let pool_ref = self.pool.get(tagged_index).unwrap();
    // SAFETY: boxcar entries have stable addresses; pool outlives the map
    let cow_key = Cow::Borrowed(unsafe { &*(pool_ref as *const F) });

    match self.map.entry(cow_key) {
      typedown_types::mapref::entry::Entry::Occupied(entry) => {
        let existing = *entry.get();
        // Another thread interned the same value concurrently
        if self.pool.get(existing).is_some() {
          return existing;
        }
        // Stale, update to our new slot
        entry.replace_entry(tagged_index);
        tagged_index
      }
      typedown_types::mapref::entry::Entry::Vacant(entry) => {
        entry.insert(tagged_index);
        tagged_index
      }
    }
  }

  #[inline]
  pub fn get(&self, tagged_index: TaggedIndex) -> Option<&F> {
    self.pool.get(tagged_index)
  }

  #[inline]
  pub fn prune(&mut self, dead_indices: impl Iterator<Item = u32>) {
    // Remove map entries BEFORE pruning pool (Cow keys still point to valid data)
    self
      .map
      .retain(|_, tagged_index| self.pool.get(*tagged_index).is_some());
    self.pool.prune(dead_indices);
  }
}

impl<F: Clone + Hash + PartialEq + Eq + 'static> Default for InternedJar<F> {
  fn default() -> Self {
    Self::new()
  }
}
