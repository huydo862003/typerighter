use std::any::TypeId;
use std::sync::atomic::AtomicUsize;

pub struct Jar;

impl Jar {
  pub fn new() -> Self {
    Self
  }
}

/// Sentinel value indicating the offset has not been set yet
pub const JAR_OFFSET_UNINIT: usize = usize::MAX;

/// Each ingredient uses this to describe its jar
pub struct JarDescriptor {
  pub db_typ_id: TypeId,
  pub size: usize,
  pub align: usize,
  /// Initialize the jar at the given pointer
  pub init: fn(*mut u8),
  /// Drop the jar at the given pointer
  pub drop: fn(*mut u8),
  /// Slot where the computed byte offset is stored after init
  pub offset: &'static AtomicUsize,
}

// SAFETY: JarDescriptor contains only sizes, fn pointers, TypeId, and a &'static ref
unsafe impl Send for JarDescriptor {}
unsafe impl Sync for JarDescriptor {}

inventory::collect!(JarDescriptor);
