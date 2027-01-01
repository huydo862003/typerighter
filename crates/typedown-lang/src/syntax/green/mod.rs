// Inspired by rust-analyzer

pub mod cache;
pub mod node;
pub mod token;

use std::fmt::Debug;
use std::hash::{Hash, Hasher as _};

use typedown_types::Hasher;
use typedown_types::either::Either;

use crate::syntax::syntax_kind::SyntaxKind;

pub use node::SyntaxNode;
pub use token::SyntaxToken;

// Bottom-up content hashes used by the cache and stored in node/token headers

pub(crate) fn compute_token_hash(kind: SyntaxKind, text: &str) -> u64 {
  let mut hasher = Hasher::default();
  hasher.write_u32(kind as u32);
  hasher.write(text.as_bytes());
  hasher.finish()
}

pub(crate) fn compute_node_hash(kind: SyntaxKind, children: &[GreenNode]) -> u64 {
  let mut hasher = Hasher::default();
  hasher.write_u32(kind as u32);
  for child in children {
    hasher.write_u64(child.cached_hash());
  }
  hasher.finish()
}

/// GreenNode: A thread-safe readonly tagged pointer to either a Node or a Token
// Tag bit 0 = node, tag bit 1 = token
pub struct GreenNode(usize);

impl GreenNode {
  /// Take ownership of a Node and store it as a tagged pointer
  #[inline(always)]
  pub fn from_node(node: SyntaxNode) -> Self {
    let ptr = node.0 as usize;
    debug_assert!(ptr & 1 == 0, "Node pointer not aligned");
    std::mem::forget(node);
    Self(ptr)
  }

  /// Take ownership of a Token and store it as a tagged pointer
  #[inline(always)]
  pub fn from_token(token: SyntaxToken) -> Self {
    let ptr = token.0 as usize;
    debug_assert!(ptr & 1 == 0, "Token pointer not aligned");
    std::mem::forget(token);
    Self(ptr | 1)
  }

  /// Returns true if this child points to a Node
  #[inline(always)]
  pub fn is_node(&self) -> bool {
    self.0 & 1 == 0
  }

  /// Returns true if this child points to a Token
  #[inline(always)]
  pub fn is_token(&self) -> bool {
    self.0 & 1 == 1
  }

  /// Returns a borrowed handle to the inner Node
  /// Returns None if this child is a token
  #[inline(always)]
  pub fn as_node(&self) -> Option<&SyntaxNode> {
    if !self.is_node() {
      return None;
    }
    unsafe { Some(&*(&self.0 as *const usize as *const SyntaxNode)) }
  }

  /// Returns an owned handle to the inner Token (ref-count bumped via Token::clone)
  /// Returns None if this child is a node
  #[inline(always)]
  pub fn as_token(&self) -> Option<SyntaxToken> {
    if !self.is_token() {
      return None;
    }
    let tmp = SyntaxToken((self.0 & !1) as *const _);
    let cloned = tmp.clone();
    std::mem::forget(tmp);
    Some(cloned)
  }

  #[inline]
  pub fn kind(&self) -> SyntaxKind {
    if self.is_token() {
      self.as_token().unwrap().kind()
    } else {
      self.as_node().unwrap().kind()
    }
  }

  /// Raw tagged pointer value, usable as a dedup key
  #[inline(always)]
  pub fn as_ptr(&self) -> usize {
    self.0
  }

  #[inline]
  pub fn text_len(&self) -> usize {
    if self.is_token() {
      self.as_token().unwrap().text_len()
    } else {
      self.as_node().unwrap().text_len()
    }
  }

  #[inline]
  pub fn cached_hash(&self) -> u64 {
    if self.is_node() {
      self.as_node().unwrap().cached_hash()
    } else {
      let token = SyntaxToken((self.0 & !1) as *const _);
      let hash = token.cached_hash();
      std::mem::forget(token);
      hash
    }
  }

  // We need to use Box<dyn Iterator> here due to rust cannot resolve recursive opaque types
  // TIL: Rust iterator type is really opaque and hardly writable. It mirrors the operations you've performed on the iterator. I think this is used for optimization
  pub fn chars<'a>(
    &'a self,
  ) -> Either<impl Iterator<Item = char>, Box<dyn Iterator<Item = char> + 'a>> {
    if self.is_token() {
      let token = self.as_token().unwrap();
      // Collect bytes first so the iterator owns its data independent of token's lifetime
      let bytes = token.bytes().to_vec();
      Either::Left(
        bytes
          .into_iter()
          .map(|byte| char::from_u32(u32::from(byte)).unwrap_or('\u{FFFD}')),
      )
    } else {
      Either::Right(Box::new(self.as_node().unwrap().chars()))
    }
  }
}

impl Clone for GreenNode {
  fn clone(&self) -> Self {
    if self.is_node() {
      let tmp = SyntaxNode(self.0 as *const _);
      let cloned = tmp.clone();
      std::mem::forget(tmp);
      Self::from_node(cloned)
    } else {
      let tmp = SyntaxToken((self.0 & !1) as *const _);
      let cloned = tmp.clone();
      std::mem::forget(tmp);
      Self::from_token(cloned)
    }
  }
}

impl Drop for GreenNode {
  #[inline]
  fn drop(&mut self) {
    if self.is_node() {
      drop(SyntaxNode(self.0 as *const _));
    } else {
      drop(SyntaxToken((self.0 & !1) as *const _));
    }
  }
}

impl PartialEq for GreenNode {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    // Pointer identity (interned nodes)
    self.0 == other.0
      // Tag bit mismatch means node vs token
      || (self.0 & 1) == (other.0 & 1)
        && self.cached_hash() == other.cached_hash()
        && if self.is_node() {
          self.as_node().unwrap() == other.as_node().unwrap()
        } else {
          self.as_token().unwrap() == other.as_token().unwrap()
        }
  }
}

impl Eq for GreenNode {}

impl Debug for GreenNode {
  #[inline]
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    if self.is_node() {
      self.as_node().unwrap().fmt(formatter)
    } else {
      self.as_token().unwrap().fmt(formatter)
    }
  }
}

impl Hash for GreenNode {
  #[inline]
  fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
    state.write_u64(self.cached_hash());
  }

  #[inline]
  fn hash_slice<H: std::hash::Hasher>(data: &[Self], state: &mut H)
  where
    Self: Sized,
  {
    state.write_usize(data.len());
    for green in data {
      state.write_u64(green.cached_hash());
    }
  }
}

unsafe impl Send for GreenNode {}
unsafe impl Sync for GreenNode {}
