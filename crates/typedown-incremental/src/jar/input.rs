use std::hash::Hash;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::core::SegPool;
use crate::core::TaggedIndex;
use crate::storage::Revision;

struct InputSlot<F> {
  fields: F,
  changed_at: AtomicU32,
}

/// Jar for input structs
/// Stores plain field tuples with a per-slot changed_at, bundled atomically
pub struct InputJar<F: Clone + Hash + PartialEq + Eq> {
  pool: SegPool<InputSlot<F>>,
}

impl<F: Clone + Hash + PartialEq + Eq> InputJar<F> {
  #[inline]
  pub fn new() -> Self {
    Self {
      pool: SegPool::new(),
    }
  }

  #[inline]
  pub fn push(&self, value: F, revision: Revision) -> TaggedIndex {
    self.pool.push(InputSlot {
      fields: value,
      changed_at: AtomicU32::new(revision.as_u32()),
    })
  }

  #[inline]
  pub fn get(&self, tagged_index: TaggedIndex) -> Option<&F> {
    self.pool.get(tagged_index).map(|slot| &slot.fields)
  }

  /// Read the struct-level changed_at for green check
  #[inline]
  pub fn changed_at(&self, tagged_index: TaggedIndex) -> Option<Revision> {
    let slot = self.pool.get(tagged_index)?;
    Some(Revision::from(slot.changed_at.load(Ordering::Acquire)))
  }

  /// # Safety
  /// Callers must ensure this is called when no other threads are accessing this
  #[inline]
  pub unsafe fn get_mut(&mut self, tagged_index: TaggedIndex) -> Option<*mut F> {
    let slot_ptr: *mut InputSlot<F> = unsafe { self.pool.get_mut(tagged_index) }?;
    Some(unsafe { &raw mut (*slot_ptr).fields })
  }

  /// Update changed_at after a setter mutation
  #[inline]
  pub fn set_changed_at(&self, tagged_index: TaggedIndex, revision: Revision) {
    if let Some(slot) = self.pool.get(tagged_index) {
      slot.changed_at.store(revision.as_u32(), Ordering::Release);
    }
  }

  #[inline]
  pub fn prune(&mut self, dead_indices: impl Iterator<Item = u32>) {
    self.pool.prune(dead_indices);
  }
}

impl<F: Clone + Hash + PartialEq + Eq> Default for InputJar<F> {
  fn default() -> Self {
    Self::new()
  }
}
