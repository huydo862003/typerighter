//! Interned string type
//!
//! Short strings are deduplicated via a global thread-safe interner
//! Long strings are stored as regular owned Strings

use std::borrow::Borrow;
use std::cell::Cell;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::sync::OnceLock;

use lasso::{Spur, ThreadedRodeo};

static INTERNER: OnceLock<ThreadedRodeo> = OnceLock::new();

const INTERN_THRESHOLD: usize = 10;

fn interner() -> &'static ThreadedRodeo {
  INTERNER.get_or_init(ThreadedRodeo::default)
}

macro_rules! preinterned {
  ($name:ident, $value:expr) => {
    #[inline]
    pub fn $name() -> Self {
      thread_local! { static S: Cell<Option<Spur>> = const { Cell::new(None) }; }
      S.with(|cell| match cell.get() {
        Some(key) => IStr::Interned(key),
        None => {
          let key = interner().get_or_intern($value);
          cell.set(Some(key));
          IStr::Interned(key)
        }
      })
    }
  };
}

impl IStr {
  preinterned!(builtin_label, "_label");
  preinterned!(builtin_icon, "_icon");
  preinterned!(builtin_meta, "_meta");
  preinterned!(builtin_ssg, "_ssg");
  preinterned!(builtin_extends, "_extends");
  preinterned!(name, "name");
  preinterned!(title, "title");
  preinterned!(description, "description");
  preinterned!(summary, "summary");
  preinterned!(image, "image");
  preinterned!(lang, "lang");
  preinterned!(format, "format");
  preinterned!(result, "result");
  preinterned!(r#where, "where");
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
    if let (Self::Interned(left), Self::Interned(right)) = (self, other)
      && left == right
    {
      return std::cmp::Ordering::Equal;
    }
    self.as_str().cmp(other.as_str())
  }
}

impl Hash for IStr {
  #[inline]
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.as_str().hash(state);
  }
}

impl Borrow<str> for IStr {
  #[inline]
  fn borrow(&self) -> &str {
    self.as_str()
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
