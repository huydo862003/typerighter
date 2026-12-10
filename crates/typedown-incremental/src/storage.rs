use std::alloc::{Layout, alloc, dealloc};
use std::any::TypeId;

use crate::JarDescriptor;
use crate::db::QueryDatabase;

/// DST for all registered jars
pub struct QueryStorage {
  data: *mut u8,
  layout: Layout,
  db_typ_id: TypeId,
}

impl QueryStorage {
  pub fn new<DB: QueryDatabase + 'static>() -> Self {
    let db_typ_id = TypeId::of::<DB>();

    let mut layout = Layout::from_size_align(0, 1).unwrap(); // Empty layout as a starting point

    let mut jar_offsets = Vec::new(); // Offset of each jar in same order as JarDescriptor

    // Compute packed layout for jars belonging to this database
    for descriptor in inventory::iter::<JarDescriptor>() {
      if descriptor.db_typ_id != db_typ_id {
        continue;
      }

      let jar_layout =
        Layout::from_size_align(descriptor.size, descriptor.align).expect("invalid jar layout");

      let (new_layout, offset) = layout.extend(jar_layout).expect("layout overflow");

      layout = new_layout;
      jar_offsets.push((offset, descriptor));
    }

    layout = layout.pad_to_align();

    // Allocate contiguous block
    let data = if layout.size() == 0 {
      std::ptr::NonNull::<u8>::dangling().as_ptr()
    } else {
      // SAFETY: layout is non-zero size
      unsafe { alloc(layout) }
    };

    // Initialize each jar in place and record its offset
    for (offset, descriptor) in &jar_offsets {
      // SAFETY: data + offset is within the allocation, properly aligned
      unsafe { (descriptor.init)(data.add(*offset)) };

      if descriptor.offset.load(::std::sync::atomic::Ordering::Relaxed) == crate::JAR_OFFSET_UNINIT {
        descriptor
          .offset
          .store(*offset, ::std::sync::atomic::Ordering::Release);
      }
    }

    Self {
      data,
      layout,
      db_typ_id,
    }
  }

  /// Raw pointer to the start of the jar data block
  #[doc(hidden)]
  #[inline(always)]
  pub fn as_data_ptr(&self) -> *const u8 {
    self.data
  }
}

impl Drop for QueryStorage {
  fn drop(&mut self) {
    // Drop each jar in reverse order
    let mut entries: Vec<_> = inventory::iter::<JarDescriptor>()
      .filter(|descriptor| descriptor.db_typ_id == self.db_typ_id)
      .filter_map(|descriptor| {
        let offset = descriptor.offset.load(::std::sync::atomic::Ordering::Acquire);
        if offset == crate::JAR_OFFSET_UNINIT { None } else { Some((offset, descriptor)) }
      })
      .collect();
    entries.sort_by(|lhs, rhs| rhs.0.cmp(&lhs.0));

    for (offset, descriptor) in entries {
      // SAFETY: data + offset points to an initialized jar of the right type
      unsafe { (descriptor.drop)(self.data.add(offset)) };
    }

    if self.layout.size() > 0 {
      // SAFETY: data was allocated with this layout
      unsafe { dealloc(self.data, self.layout) };
    }
  }
}
