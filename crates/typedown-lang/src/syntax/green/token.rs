//! Syntax Token: The leaf node in the AST
//! Use the same SyntaxKind as Syntax Node

use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering};

use typedown_types::istr::IStr;

use crate::syntax::green::cache::Cache;
use crate::syntax::syntax_kind::SyntaxKind;

pub(super) struct TokenBody {
  pub(super) ref_count: AtomicUsize,
  pub(super) kind: SyntaxKind,
  pub(super) cached_hash: u64,
  pub(super) text: IStr,
}

/// The leaf node in the green tree
pub struct SyntaxToken(pub(super) *const TokenBody);

impl SyntaxToken {
  #[inline(always)]
  pub(crate) fn new(cache: &mut Cache, kind: SyntaxKind, text: &str) -> Self {
    cache.token(kind, text)
  }

  pub(crate) fn from_raw_parts(kind: SyntaxKind, text: &str) -> Self {
    let cached_hash = compute_token_hash(kind, text);
    let body = Box::new(TokenBody {
      ref_count: AtomicUsize::new(1),
      kind,
      cached_hash,
      text: IStr::new(text),
    });
    Self(Box::into_raw(body))
  }

  #[inline(always)]
  pub fn cached_hash(&self) -> u64 {
    unsafe { (*self.0).cached_hash }
  }

  #[inline(always)]
  pub fn kind(&self) -> SyntaxKind {
    unsafe { (*self.0).kind }
  }

  pub fn chars(&self) -> impl Iterator<Item = char> + '_ {
    unsafe { (*self.0).text.as_str().chars() }
  }

  #[inline(always)]
  pub fn text(&self) -> Option<IStr> {
    Some(unsafe { (*self.0).text.clone() })
  }

  #[inline(always)]
  pub fn text_str(&self) -> Option<&str> {
    Some(unsafe { (*self.0).text.as_str() })
  }

  #[inline(always)]
  pub fn bytes(&self) -> &[u8] {
    unsafe { (*self.0).text.as_str().as_bytes() }
  }

  #[inline(always)]
  pub fn text_len(&self) -> usize {
    unsafe { (*self.0).text.as_str().len() }
  }
}

impl Clone for SyntaxToken {
  /// The clone is very cheap
  /// Suggest to use clone instead of &
  #[inline(always)]
  fn clone(&self) -> Self {
    // Currently use AcqRel for extra safety
    unsafe { (*self.0).ref_count.fetch_add(1, Ordering::AcqRel) };
    Self(self.0)
  }
}

impl Drop for SyntaxToken {
  fn drop(&mut self) {
    // Currently use AcqRel for extra safety
    let previous = unsafe { (*self.0).ref_count.fetch_sub(1, Ordering::AcqRel) };
    if previous != 1 {
      return;
    }
    unsafe { drop(Box::from_raw(self.0 as *mut TokenBody)) };
  }
}

impl PartialEq for SyntaxToken {
  fn eq(&self, other: &Self) -> bool {
    self.0 == other.0
      || self.cached_hash() == other.cached_hash()
        && self.kind() == other.kind()
        && self.bytes() == other.bytes()
  }
}

impl Eq for SyntaxToken {}

impl std::fmt::Debug for SyntaxToken {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let text: String = self.chars().collect();
    write!(formatter, "{:?}({:?})", self.kind(), text)
  }
}

impl Hash for SyntaxToken {
  #[inline]
  fn hash<H: Hasher>(&self, state: &mut H) {
    state.write_u64(self.cached_hash());
  }

  fn hash_slice<H: Hasher>(data: &[Self], state: &mut H)
  where
    Self: Sized,
  {
    state.write_usize(data.len());
    for token in data {
      state.write_u64(token.cached_hash());
    }
  }
}

use super::compute_token_hash;

unsafe impl Send for SyntaxToken {}
unsafe impl Sync for SyntaxToken {}
