//! A non-thread safe interner for node/token deduplication
//! Cannot ensure across-thread uniqueness
//! Equal pointers -> Equal node/token
//! Different pointers -> Not sure

use std::cell::RefCell;
use std::rc::Rc;

use hashbrown::HashMap;
use hashbrown::hash_map::RawEntryMut;

use super::GreenNode;
use super::node::SyntaxNode;
use super::token::SyntaxToken;
use super::{compute_node_hash, compute_token_hash};
use crate::syntax::syntax_kind::SyntaxKind;

thread_local! {
  static CACHE: Rc<RefCell<Cache>> = Rc::new(RefCell::new(Cache::new()));
}

/// A non-thread safe interner for node/token deduplication
#[derive(Default)]
pub struct Cache {
  // We use HashMap instead of HashSet to access the raw entry API
  // This avoids allocating just to check if an entry exists
  tokens: HashMap<SyntaxToken, ()>,
  nodes: HashMap<SyntaxNode, ()>,
}

/// Access the thread-local green cache
pub fn with_green_cache<F, R>(func: F) -> R
where
  F: FnOnce(&mut Cache) -> R,
{
  CACHE.with(|cache| func(&mut cache.borrow_mut()))
}

/// Get a clone of the thread-local green cache handle
#[inline(always)]
pub fn green_cache() -> Rc<RefCell<Cache>> {
  CACHE.with(|cache| cache.clone())
}

impl Cache {
  #[inline(always)]
  pub fn new() -> Self {
    Self::default()
  }

  /// Get or create an interned token
  pub fn token(&mut self, kind: SyntaxKind, bytes: &[u8]) -> SyntaxToken {
    // Use the content hash directly as the bucket hash to avoid re-hashing
    let hash = compute_token_hash(kind, bytes);

    let entry = self.tokens.raw_entry_mut().from_hash(hash, |existing| {
      existing.cached_hash() == hash && existing.kind() == kind && existing.bytes() == bytes
    });

    match entry {
      RawEntryMut::Occupied(entry) => entry.key().clone(),
      RawEntryMut::Vacant(entry) => {
        let token = SyntaxToken::from_raw_parts(kind, bytes.to_vec());
        entry.insert_hashed_nocheck(hash, token.clone(), ());
        token
      }
    }
  }

  /// Get or create an interned node, skipping the cache for large subtrees (>4 children)
  pub fn node(&mut self, kind: SyntaxKind, children: &[GreenNode]) -> SyntaxNode {
    if children.len() > 4 {
      return SyntaxNode::from_raw_parts(kind, children);
    }

    // Use the content hash directly as the bucket hash
    let hash = compute_node_hash(kind, children);

    let entry = self.nodes.raw_entry_mut().from_hash(hash, |existing| {
      existing.cached_hash() == hash && existing.kind() == kind && existing.children() == children
    });

    match entry {
      RawEntryMut::Occupied(entry) => entry.key().clone(),
      RawEntryMut::Vacant(entry) => {
        let node = SyntaxNode::from_raw_parts(kind, children);
        entry.insert_hashed_nocheck(hash, node.clone(), ());
        node
      }
    }
  }
}
