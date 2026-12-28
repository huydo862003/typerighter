use std::alloc::{Layout, alloc, dealloc};
use std::fmt::{self, Debug};
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::GreenNode;
use crate::syntax::syntax_kind::SyntaxKind;

pub(super) struct NodeHeader {
  pub(super) ref_count: AtomicUsize,
  pub(super) kind: SyntaxKind,
  pub(super) cached_hash: u64,
  pub(super) text_length: usize,
  pub(super) n_children: u32,
}

/// An interior node in the green tree
pub struct SyntaxNode(pub(super) *const NodeHeader);

impl SyntaxNode {
  #[inline]
  fn layout(n: usize) -> (Layout, usize) {
    Layout::new::<NodeHeader>()
      .extend(Layout::array::<GreenNode>(n).unwrap())
      .unwrap()
  }

  pub(super) fn from_raw_parts(kind: SyntaxKind, children: &[GreenNode]) -> Self {
    let lenth = children.len();
    let text_length = children.iter().map(|child| child.text_len()).sum();
    let cached_hash = compute_node_hash(kind, children);
    let (layout, children_offset) = Self::layout(lenth);

    unsafe {
      let base = alloc(layout);
      assert!(!base.is_null(), "allocation failed");

      (base as *mut NodeHeader).write(NodeHeader {
        ref_count: AtomicUsize::new(1),
        kind,
        cached_hash,
        text_length,
        n_children: lenth as u32,
      });

      // Clone each child (bumps ref-count) and write into the allocation
      let children_ptr = base.add(children_offset) as *mut GreenNode;
      for (index, child) in children.iter().enumerate() {
        children_ptr.add(index).write(child.clone());
      }

      Self(base as *const NodeHeader)
    }
  }

  #[inline]
  pub fn kind(&self) -> SyntaxKind {
    unsafe { (*self.0).kind }
  }

  #[inline]
  pub fn text_len(&self) -> usize {
    unsafe { (*self.0).text_length }
  }

  #[inline(always)]
  pub fn cached_hash(&self) -> u64 {
    unsafe { (*self.0).cached_hash }
  }

  pub fn chars(&self) -> impl Iterator<Item = char> {
    self.children().iter().flat_map(|child| child.chars())
  }

  #[inline]
  pub fn n_children(&self) -> u32 {
    unsafe { (*self.0).n_children }
  }

  /// Returns a slice of this node's children
  #[inline]
  pub fn children(&self) -> &[GreenNode] {
    unsafe {
      let n = (*self.0).n_children as usize;
      let (_, offset) = Self::layout(n);
      let ptr = (self.0 as *const u8).add(offset) as *const GreenNode;
      std::slice::from_raw_parts(ptr, n)
    }
  }
}

impl Clone for SyntaxNode {
  /// The clone is very cheap
  /// Suggest to use clone instead of &
  #[inline]
  fn clone(&self) -> Self {
    unsafe { (*self.0).ref_count.fetch_add(1, Ordering::AcqRel) };
    Self(self.0)
  }
}

impl Drop for SyntaxNode {
  fn drop(&mut self) {
    let previous = unsafe { (*self.0).ref_count.fetch_sub(1, Ordering::AcqRel) };
    if previous != 1 {
      return;
    }
    unsafe {
      let n = (*self.0).n_children as usize;
      let (layout, offset) = Self::layout(n);
      let children_ptr = (self.0 as *mut u8).add(offset) as *mut GreenNode;
      for index in 0..n {
        std::ptr::drop_in_place(children_ptr.add(index));
      }
      dealloc(self.0 as *mut u8, layout);
    }
  }
}

impl PartialEq for SyntaxNode {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.0 == other.0
      || self.cached_hash() == other.cached_hash()
        && self.kind() == other.kind()
        && self.children() == other.children()
  }
}

impl Eq for SyntaxNode {}

impl Debug for SyntaxNode {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("SyntaxNode")
      .field("kind", &self.kind())
      .field("children", &self.children())
      .finish()
  }
}

impl Hash for SyntaxNode {
  #[inline]
  fn hash<H: Hasher>(&self, state: &mut H) {
    state.write_u64(self.cached_hash());
  }

  fn hash_slice<H: Hasher>(data: &[Self], state: &mut H)
  where
    Self: Sized,
  {
    state.write_usize(data.len());
    for node in data {
      state.write_u64(node.cached_hash());
    }
  }
}

use super::compute_node_hash;

unsafe impl Send for SyntaxNode {}
unsafe impl Sync for SyntaxNode {}
