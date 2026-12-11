use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicU32, Ordering};

use super::TaggedIndex;

/// Lock-free, append-only pool with generation-tagged slots and single-threaded pruning
pub struct SegPool<T> {
  data: boxcar::Vec<PoolEntry<T>>,
  free_list: Vec<u32>,
  free_cursor: AtomicU32,
  generation: AtomicU32,
}

struct PoolEntry<T> {
  value: UnsafeCell<T>,
  generation: AtomicU32,
}

// SAFETY: PoolEntry is only mutated when exclusively claimed via atomic cursor
unsafe impl<T: Send> Send for PoolEntry<T> {}
unsafe impl<T: Send + Sync> Sync for PoolEntry<T> {}

impl<T> SegPool<T> {
  #[inline]
  pub fn new() -> Self {
    Self {
      data: boxcar::Vec::new(),
      free_list: Vec::new(),
      free_cursor: AtomicU32::new(0),
      generation: AtomicU32::new(0),
    }
  }

  /// Sentinel generation that indicates a slot is being written to
  const WRITING: u32 = u32::MAX;

  /// Allocate a slot - lock-free, safe to call from multiple threads
  #[inline]
  pub fn push(&self, value: T) -> TaggedIndex {
    let generation = self.generation.load(Ordering::Relaxed);

    // Try to claim a free list slot
    let cursor = self.free_cursor.fetch_add(1, Ordering::Relaxed) as usize;

    if cursor < self.free_list.len() {
      let index = self.free_list[cursor];
      let entry = &self.data[index as usize];
      // SAFETY:
      // - Only one writer thread can reach (1a) for an entry value, as the cursor is fetched and added so it's unique
      // - The slot's generation is already WRITING (set by prune), so no need to invalidate here
      // - Other reader threads:
      //   1. If the writer thread hasn't reached (1b), there's no way the reader thread can get past (2a), as the generation is still WRITING
      //   2. If the writer thread has gotten past (1b), then if the reader threads can get past (2a) the Acquire read in (2a) will synchronize with (1b) Release write, therefore, (1a) establishes a well-defined happens-before ordering with (2b)
      // Use ptr::write to avoid dropping the already-dropped value from prune
      unsafe { entry.value.get().write(value) }; // (1a)
      // Publish the real generation so new readers can access the value
      entry.generation.store(generation, Ordering::Release); // (1b)
      return TaggedIndex::with_generation(index, generation);
    }

    // Free list exhausted, append
    let index = self.data.push(PoolEntry {
      value: UnsafeCell::new(value),
      generation: AtomicU32::new(generation),
    });
    TaggedIndex::with_generation(index as u32, generation)
  }

  /// Get a reference to a value by tagged index
  /// Returns None if stale reference
  #[inline]
  pub fn get(&self, tagged_index: TaggedIndex) -> Option<&T> {
    let entry = self.data.get(tagged_index.index() as usize)?;
    if entry.generation.load(Ordering::Acquire) != tagged_index.generation()
    /* (2a) */
    {
      return None;
    }
    // SAFETY: generation matches so the slot is initialized and not being written
    Some(unsafe { &*entry.value.get() }) // (2b)
  }

  /// Get a mutable pointer to a value by tagged index
  /// Returns None if stale reference
  ///
  /// # Safety
  /// Callers must ensure this is only ever called when no other threads are accessing this
  #[inline]
  pub unsafe fn get_mut(&mut self, tagged_index: TaggedIndex) -> Option<*mut T> {
    let entry = self.data.get(tagged_index.index() as usize)?;
    if entry.generation.load(Ordering::Acquire) != tagged_index.generation() {
      return None;
    }
    Some(entry.value.get())
  }

  /// Single-threaded prune: drop dead values and collect indices into the free list
  /// Called only after all worker threads have joined
  #[inline]
  pub fn prune(&mut self, dead_indices: impl Iterator<Item = u32>) {
    // Keep unconsumed slots from previous round
    let cursor = self.free_cursor.load(Ordering::Relaxed) as usize;
    if cursor < self.free_list.len() {
      self.free_list.drain(..cursor);
    } else {
      self.free_list.clear();
    }

    // Drop dead values and add to free list
    for index in dead_indices {
      let entry = &self.data[index as usize];
      // SAFETY: single-threaded, slot holds a valid T from a previous push
      unsafe { std::ptr::drop_in_place(entry.value.get()) };
      // Mark slot as dead so get() fails even if generation wraps
      entry.generation.store(Self::WRITING, Ordering::Relaxed);
      self.free_list.push(index);
    }

    self.free_cursor.store(0, Ordering::Relaxed);
    self.generation.fetch_add(1, Ordering::Relaxed);
  }
}

impl<T> Default for SegPool<T> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}
