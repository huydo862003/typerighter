use crate::core::SegPool;
use crate::core::TaggedIndex;

/// Jar for derived structs, stores field tuples directly
pub struct DerivedJar<F: Clone> {
  pool: SegPool<F>,
}

impl<F: Clone> DerivedJar<F> {
  #[inline]
  pub fn new() -> Self {
    Self {
      pool: SegPool::new(),
    }
  }

  #[inline]
  pub fn push(&self, value: F) -> TaggedIndex {
    self.pool.push(value)
  }

  #[inline]
  pub fn get(&self, tagged_index: TaggedIndex) -> Option<&F> {
    self.pool.get(tagged_index)
  }

  #[inline]
  pub fn prune(&mut self, dead_indices: impl Iterator<Item = u32>) {
    self.pool.prune(dead_indices);
  }
}

impl<F: Clone> Default for DerivedJar<F> {
  fn default() -> Self {
    Self::new()
  }
}
