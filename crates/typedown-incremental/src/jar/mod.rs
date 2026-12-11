mod derived;
mod input;
mod interned;
mod query;

use std::any::TypeId;
use std::sync::atomic::AtomicUsize;

use crate::core::TaggedIndex;
use crate::storage::Revision;

pub use derived::DerivedJar;
pub use input::InputJar;
pub use interned::InternedJar;
pub use query::QueryJar;
pub use query::QueryJarEntryLookup;

/// Sentinel value indicating the offset has not been set yet
pub const JAR_OFFSET_UNINIT: usize = usize::MAX;

/// (jar_ptr, db_ptr, index, recorded_changed_at) -> true if still green
pub type GreenCheckFn = fn(*const u8, *const u8, TaggedIndex, Revision) -> bool;

/// Each ingredient uses this to describe its jar for QueryStorage layout
pub struct JarDescriptor {
  /// TypeId of the database this jar belongs to (used to filter during QueryStorage init)
  pub db_typ_id: TypeId,
  pub size: usize,
  pub align: usize,
  /// Initialize the jar at the given pointer
  pub init: fn(*mut u8),
  /// Drop the jar at the given pointer
  pub drop: fn(*mut u8),
  /// Slot where the computed byte offset is stored after init
  pub offset: &'static AtomicUsize,
  /// Check if a dependency has changed since the recorded changed_at
  /// None means always green (interned or derived with no inputs)
  pub green_check: Option<GreenCheckFn>,
}

// SAFETY: JarDescriptor contains only sizes, fn pointers, and a &'static ref
unsafe impl Send for JarDescriptor {}
unsafe impl Sync for JarDescriptor {}

inventory::collect!(JarDescriptor);
