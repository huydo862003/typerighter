//! Interned string type
//!
//! Short strings are deduplicated via a global thread-safe interner
//! Long strings are stored as regular owned Strings

use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::sync::OnceLock;

use lasso::{Spur, ThreadedRodeo};
use rustc_hash::FxBuildHasher;

static INTERNER: OnceLock<ThreadedRodeo<Spur, FxBuildHasher>> = OnceLock::new();

const INTERN_THRESHOLD: usize = 16;

pub(crate) fn interner() -> &'static ThreadedRodeo<Spur, FxBuildHasher> {
  INTERNER.get_or_init(|| ThreadedRodeo::with_hasher(FxBuildHasher))
}

/// A string that is either interned (short/repeated) or ref-counted (long)
/// Clone is always cheap: Spur is Copy, Arc is an atomic refcount bump
#[derive(Clone)]
pub enum IStr {
  Interned(Spur),
  Local(Arc<str>),
}

impl IStr {
  #[inline]
  pub fn new(value: &str) -> Self {
    if value.len() <= INTERN_THRESHOLD {
      Self::Interned(interner().get_or_intern(value))
    } else {
      Self::Local(Arc::from(value))
    }
  }

  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Interned(key) => interner().resolve(key),
      Self::Local(rc) => rc,
    }
  }

  #[inline]
  pub fn is_empty(&self) -> bool {
    *self == Self::constant_empty()
  }

  #[inline]
  pub fn into_string(self) -> String {
    match self {
      Self::Interned(key) => interner().resolve(&key).to_string(),
      Self::Local(rc) => rc.to_string(),
    }
  }
}

impl PartialEq for IStr {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Interned(left), Self::Interned(right)) => left == right,
      _ => self.as_str() == other.as_str(),
    }
  }
}

impl Eq for IStr {}

impl PartialOrd for IStr {
  #[inline]
  fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
    Some(self.cmp(other))
  }
}

impl Ord for IStr {
  #[inline]
  fn cmp(&self, other: &Self) -> std::cmp::Ordering {
    match (self, other) {
      (Self::Interned(left), Self::Interned(right)) => left.cmp(right),
      (Self::Interned(_), Self::Local(_)) => std::cmp::Ordering::Less,
      (Self::Local(_), Self::Interned(_)) => std::cmp::Ordering::Greater,
      (Self::Local(left), Self::Local(right)) => left.cmp(right),
    }
  }
}

impl Hash for IStr {
  #[inline]
  fn hash<H: Hasher>(&self, state: &mut H) {
    match self {
      Self::Interned(key) => {
        0u8.hash(state);
        key.hash(state);
      }
      Self::Local(value) => {
        1u8.hash(state);
        value.hash(state);
      }
    }
  }
}

impl fmt::Debug for IStr {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Debug::fmt(self.as_str(), formatter)
  }
}

impl fmt::Display for IStr {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(self.as_str(), formatter)
  }
}

impl From<&str> for IStr {
  #[inline]
  fn from(value: &str) -> Self {
    Self::new(value)
  }
}

impl From<String> for IStr {
  #[inline]
  fn from(value: String) -> Self {
    Self::new(&value)
  }
}

impl Default for IStr {
  #[inline]
  fn default() -> Self {
    Self::constant_empty()
  }
}

impl AsRef<str> for IStr {
  #[inline]
  fn as_ref(&self) -> &str {
    self.as_str()
  }
}

impl PartialEq<str> for IStr {
  #[inline]
  fn eq(&self, other: &str) -> bool {
    self.as_str() == other
  }
}

impl PartialEq<&str> for IStr {
  #[inline]
  fn eq(&self, other: &&str) -> bool {
    self.as_str() == *other
  }
}

impl PartialEq<String> for IStr {
  #[inline]
  fn eq(&self, other: &String) -> bool {
    self.as_str() == other.as_str()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn short_strings_are_interned_and_deduplicated() {
    let left = IStr::new("name");
    let right = IStr::new("name");
    assert!(matches!(left, IStr::Interned(_)));
    assert_eq!(left, right);
  }

  #[test]
  fn long_strings_are_owned() {
    let long = "a".repeat(200);
    let handle = IStr::new(&long);
    assert!(matches!(handle, IStr::Local(_)));
    assert_eq!(handle.as_str(), long);
  }

  #[test]
  fn interned_equals_local_with_same_content() {
    let interned = IStr::new("test");
    let local = IStr::Local(Arc::from("test"));
    assert_eq!(interned, local);
  }

  #[test]
  fn partial_eq_with_str() {
    let handle = IStr::new("test");
    assert_eq!(handle, "test");
  }

  #[test]
  fn from_string_interns_short_string() {
    let handle = IStr::from("hello".to_string());
    assert!(matches!(handle, IStr::Interned(_)));
  }

  #[test]
  fn into_string_works() {
    let handle = IStr::new("world");
    assert_eq!(handle.into_string(), "world");
  }
}
