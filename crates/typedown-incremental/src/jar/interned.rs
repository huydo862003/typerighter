use std::hash::Hash;

use dashmap::DashMap;

use crate::core::SegPool;
use crate::core::TaggedIndex;

/// Jar for interned values, deduplicates via dashmap
pub struct InternedJar<F: Clone + Hash + PartialEq + Eq> {
  pool: SegPool<F>,
  map: DashMap<F, TaggedIndex>,
}

impl<F: Clone + Hash + PartialEq + Eq> InternedJar<F> {
  #[inline]
  pub fn new() -> Self {
    Self {
      pool: SegPool::new(),
      map: DashMap::new(),
    }
  }

  /// Intern a value, returning an existing index if already present
  #[inline]
  pub fn intern(&self, value: F) -> TaggedIndex {
    // Fast path: read-only check avoids write lock
    if let Some(entry) = self.map.get(&value) {
      let tagged_index = *entry.value();
      if self.pool.get(tagged_index).is_some() {
        return tagged_index;
      }
      // Stale, fall through to re-intern
    }
    // Slow path: hold entry lock, only push if actually vacant
    match self.map.entry(value.clone()) {
      dashmap::mapref::entry::Entry::Occupied(mut entry) => {
        let tagged_index = *entry.get();
        // Double-check under lock, slot may be stale after prune
        if self.pool.get(tagged_index).is_some() {
          return tagged_index;
        }
        // Re-intern: push new slot and update map entry
        let new_tagged_index = self.pool.push(value);
        entry.insert(new_tagged_index);
        new_tagged_index
      }
      dashmap::mapref::entry::Entry::Vacant(entry) => {
        let tagged_index = self.pool.push(value);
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
    self.pool.prune(dead_indices);
    // Remove map entries pointing to dead pool slots
    self
      .map
      .retain(|_, tagged_index| self.pool.get(*tagged_index).is_some());
  }
}

impl<F: Clone + Hash + PartialEq + Eq> Default for InternedJar<F> {
  fn default() -> Self {
    Self::new()
  }
}
