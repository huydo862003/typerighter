//! A slot index paired with a generation tag for ABA-safe reuse
//! [  generation (16 bits)  |  index (32 bits)  ]
//!
//! 16-bit generation is enough since it only needs to survive one prune cycle

use std::fmt::{Debug, Formatter};

const INDEX_BITS: u32 = 32;
const INDEX_MASK: u64 = (1 << INDEX_BITS) - 1;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaggedIndex(u64);

impl TaggedIndex {
  pub const NONE: Self = Self(u64::MAX);

  pub const fn new(index: u32) -> Self {
    Self(index as u64)
  }

  pub const fn with_generation(index: u32, generation: u32) -> Self {
    Self((generation as u64) << INDEX_BITS | index as u64)
  }

  pub const fn index(self) -> u32 {
    (self.0 & INDEX_MASK) as u32
  }

  pub const fn generation(self) -> u32 {
    (self.0 >> INDEX_BITS) as u32
  }

  pub const fn next_generation(self) -> Self {
    Self(((self.generation().wrapping_add(1) as u64) << INDEX_BITS) | self.index() as u64)
  }

  pub const fn is_none(self) -> bool {
    self.0 == u64::MAX
  }
}

impl From<TaggedIndex> for u64 {
  fn from(tagged: TaggedIndex) -> u64 {
    tagged.0
  }
}

impl From<u64> for TaggedIndex {
  fn from(value: u64) -> Self {
    Self(value)
  }
}

impl Debug for TaggedIndex {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    if self.is_none() {
      write!(formatter, "TaggedIndex::NONE")
    } else {
      write!(
        formatter,
        "TaggedIndex({}@gen{})",
        self.index(),
        self.generation()
      )
    }
  }
}
