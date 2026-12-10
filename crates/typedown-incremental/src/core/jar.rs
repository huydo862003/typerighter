use std::any::TypeId;
use std::hash::Hash;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use super::TaggedIndex;

/// Lock-free jar for storing ingredient entries
pub struct Jar<F: Clone + Hash + PartialEq + Eq> {
  data: boxcar::Vec<JarEntry<F>>,
  free_list: Vec<u32>,
  free_cursor: AtomicU32,
  generation: AtomicU32,
}

struct JarEntry<F> {
  value: F,
  generation: u32,
}

impl<F: Clone + Hash + PartialEq + Eq> Jar<F> {
  pub fn new() -> Self {
    Self {
      data: boxcar::Vec::new(),
      free_list: Vec::new(),
      free_cursor: AtomicU32::new(0),
      generation: AtomicU32::new(0),
    }
  }

  /// Allocate a slot - lock-free, safe to call from multiple threads
  pub fn alloc(&self, value: F) -> TaggedIndex {
    let generation = self.generation.load(Ordering::Relaxed);

    // Try to claim a free list slot
    let cursor = self.free_cursor.fetch_add(1, Ordering::Relaxed);
    if (cursor as usize) < self.free_list.len() {
      let index = self.free_list[cursor as usize];
      // Overwrite the entry at this index
      // SAFETY: index was in free_list so the slot exists, and only one  thread wins each cursor position
      // boxcar::Vec doesn't support mutation, so push a new entry and waste the old slot - it's dead after prune anyway
      let new_index = self.data.push(JarEntry { value, generation });
      return TaggedIndex::with_generation(new_index as u32, generation);
    }

    // Free list exhausted - append to boxcar vec
    let index = self.data.push(JarEntry { value, generation });
    TaggedIndex::with_generation(index as u32, generation)
  }

  /// Get a reference to a value by tagged index
  /// Returns None if the generation doesn't match (stale reference)
  #[inline]
  pub fn get(&self, tagged: TaggedIndex) -> Option<&F> {
    let index = tagged.index() as usize;
    let entry = self.data.get(index)?;
    if entry.generation != tagged.generation() {
      return None;
    }
    Some(&entry.value)
  }

  /// Single-threaded prune: collect dead entries into the free list
  /// Call only after all worker threads have joined
  pub fn prune(&mut self, dead_indices: impl Iterator<Item = u32>) {
    self.free_list.clear();
    self.free_list.extend(dead_indices);
    self.free_cursor.store(0, Ordering::Relaxed);
    self.generation.fetch_add(1, Ordering::Relaxed);
  }

  pub fn current_generation(&self) -> u32 {
    self.generation.load(Ordering::Relaxed)
  }
}

/// Sentinel value indicating the offset has not been set yet
pub const JAR_OFFSET_UNINIT: usize = usize::MAX;

/// Each ingredient uses this to describe its jar
pub struct JarDescriptor {
  pub db_typ_id: TypeId,
  pub size: usize,
  pub align: usize,
  /// Initialize the jar at the given pointer
  pub init: fn(*mut u8),
  /// Drop the jar at the given pointer
  pub drop: fn(*mut u8),
  /// Slot where the computed byte offset is stored after init
  pub offset: &'static AtomicUsize,
}

// SAFETY: JarDescriptor contains only sizes, fn pointers, TypeId, and a &'static ref
unsafe impl Send for JarDescriptor {}
unsafe impl Sync for JarDescriptor {}

inventory::collect!(JarDescriptor);
