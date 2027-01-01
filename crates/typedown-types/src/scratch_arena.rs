//! Stack-based scratch arena for avoiding per-node Vec allocations

/// A reusable buffer supporting nested scratch frames with debug top-of-stack checks
#[derive(Debug, Clone)]
pub struct ScratchArena<T> {
  items: Vec<T>,
  #[cfg(debug_assertions)]
  depth: usize,
}

impl<T> Default for ScratchArena<T> {
  fn default() -> Self {
    Self::new()
  }
}

impl<T> ScratchArena<T> {
  #[inline]
  pub fn new() -> Self {
    Self {
      items: Vec::new(),
      #[cfg(debug_assertions)]
      depth: 0,
    }
  }

  #[inline]
  pub fn with_capacity(capacity: usize) -> Self {
    Self {
      items: Vec::with_capacity(capacity),
      #[cfg(debug_assertions)]
      depth: 0,
    }
  }

  #[inline]
  fn assert_top(&self, frame: ScratchVec) {
    #[cfg(debug_assertions)]
    debug_assert_eq!(
      frame.depth, self.depth,
      "ScratchArena frame used out of LIFO order"
    );
    let _ = frame;
  }

  /// Open a new scratch frame at the current top of the stack.
  #[inline]
  pub fn new_frame(&mut self) -> ScratchVec {
    #[cfg(debug_assertions)]
    {
      self.depth += 1;
      ScratchVec {
        checkpoint: self.items.len(),
        depth: self.depth,
      }
    }
    #[cfg(not(debug_assertions))]
    {
      ScratchVec {
        checkpoint: self.items.len(),
      }
    }
  }

  /// Push an item onto the active top frame.
  #[inline]
  pub fn push(&mut self, frame: ScratchVec, item: T) {
    self.assert_top(frame);
    self.items.push(item);
  }

  /// Pop an item from the active top frame, returning `None` if the frame is empty
  #[inline]
  pub fn pop(&mut self, frame: ScratchVec) -> Option<T> {
    self.assert_top(frame);
    if self.items.len() > frame.checkpoint {
      self.items.pop()
    } else {
      None
    }
  }

  /// Extend the active top frame with items from an iterator
  #[inline]
  pub fn extend<I: IntoIterator<Item = T>>(&mut self, frame: ScratchVec, iter: I) {
    self.assert_top(frame);
    self.items.extend(iter);
  }

  /// View items pushed into the active top frame.
  #[inline]
  pub fn slice(&self, frame: ScratchVec) -> &[T] {
    self.assert_top(frame);
    &self.items[frame.checkpoint..]
  }

  /// Mutably view items pushed into the active top frame.
  #[inline]
  pub fn slice_mut(&mut self, frame: ScratchVec) -> &mut [T] {
    self.assert_top(frame);
    &mut self.items[frame.checkpoint..]
  }

  /// Pop the active top frame and discard all items pushed into it
  #[inline]
  pub fn finish(&mut self, frame: ScratchVec) {
    self.assert_top(frame);
    self.items.truncate(frame.checkpoint);
    #[cfg(debug_assertions)]
    {
      self.depth -= 1;
    }
  }

  #[inline]
  pub fn len(&self) -> usize {
    self.items.len()
  }

  #[inline]
  pub fn is_empty(&self) -> bool {
    self.items.is_empty()
  }

  #[inline]
  pub fn clear(&mut self) {
    self.items.clear();
    #[cfg(debug_assertions)]
    {
      self.depth = 0;
    }
  }
}

/// A lightweight token representing an active frame on a [`ScratchArena`]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScratchVec {
  checkpoint: usize,
  #[cfg(debug_assertions)]
  depth: usize,
}
