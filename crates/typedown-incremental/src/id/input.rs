//! Input declaration engine for the incremental database

/// A fast id for an input state
/// Input id is bound to a database's lifetime
pub trait InputId: super::Id + From<u32> + Into<u32> {
  /// Marker used by macros to verify a type implements InputId at compile time
  #[cfg(debug_assertions)]
  #[doc(hidden)]
  const __TYPEDOWN_INPUT_ID: () = ();

  fn iter<DB: crate::QueryDatabase + ?Sized>(db: &DB) -> Vec<Self>
  where
    Self: Sized;
}
