use std::alloc::{Layout, alloc, dealloc};
use std::any::TypeId;
use std::cell::RefCell;
use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::JAR_OFFSET_UNINIT;
use crate::JarDescriptor;
use crate::TaggedIndex;
use crate::db::QueryDatabase;
use crate::dependency::DependencyId;

use super::Revision;
use super::dependency_arena::DependencyArena;

crate::task_thread_local! {
  pub(crate) static DEPENDENCY_ARENA: RefCell<DependencyArena> = RefCell::new(DependencyArena::new());
}

/// Panic payload emitted when a query computation is cancelled
pub struct Cancelled;

impl Cancelled {
  pub fn catch<F: FnOnce() -> R + std::panic::UnwindSafe, R>(func: F) -> Result<R, Cancelled> {
    std::panic::catch_unwind(func).map_err(|payload| {
      if payload.is::<Cancelled>() {
        Cancelled
      } else {
        std::panic::resume_unwind(payload)
      }
    })
  }
}

/// Panic payload emitted when a query cycle is detected
pub struct QueryCycle {
  pub jar_offset: u32,
  pub entry_index: u32,
}

/// Contiguous block of jars for database D
pub struct QueryStorage<D: QueryDatabase> {
  jar_data: *mut u8,
  layout: Layout,
  revision: Revision,
  jar_table: HashMap<u32, &'static JarDescriptor>,
  cancelled: AtomicBool,
  latches: crate::tasks::QueryLatches,
  _db: PhantomData<fn() -> D>,
}

// SAFETY: data points to a contiguous block of jars, all of which handle their own synchronization
unsafe impl<D: QueryDatabase> Send for QueryStorage<D> {}
unsafe impl<D: QueryDatabase> Sync for QueryStorage<D> {}

impl<D: QueryDatabase> QueryStorage<D> {
  pub fn new() -> Self {
    let db_typ_id = TypeId::of::<D>();
    let mut layout = Layout::from_size_align(0, 1).unwrap();
    let mut jar_offsets = Vec::new();

    // Collect only jars belonging to this database type
    for descriptor in inventory::iter::<JarDescriptor> {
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
    let jar_data = if layout.size() == 0 {
      std::ptr::NonNull::<u8>::dangling().as_ptr()
    } else {
      // SAFETY: layout is non-zero size
      unsafe { alloc(layout) }
    };

    // Initialize each jar in place and build lookup table
    let mut jar_table = HashMap::new();
    for (offset, descriptor) in &jar_offsets {
      // SAFETY: data + offset is within the allocation, properly aligned
      unsafe { (descriptor.init)(jar_data.add(*offset)) };

      if descriptor
        .offset
        .load(::std::sync::atomic::Ordering::Relaxed)
        == JAR_OFFSET_UNINIT
      {
        descriptor
          .offset
          .store(*offset, ::std::sync::atomic::Ordering::Release);
      }

      jar_table.insert(*offset as u32, *descriptor);
    }

    Self {
      jar_data,
      layout,
      revision: Revision::ZERO,
      jar_table,
      cancelled: AtomicBool::new(false),
      latches: crate::tasks::QueryLatches::default(),
      _db: PhantomData,
    }
  }

  pub fn revision(&self) -> Revision {
    self.revision
  }

  pub fn advance_revision(&mut self) -> Revision {
    self.cancelled.store(false, Ordering::Relaxed);
    self.revision = self.revision.next();
    self.revision
  }

  /// Signal all in-progress query computations to stop
  pub fn cancel(&self) {
    self.cancelled.store(true, Ordering::Relaxed);
  }

  pub fn reset_cancelled(&self) {
    self.cancelled.store(false, Ordering::Relaxed);
  }

  /// Panics with `Cancelled` if `cancel()` was called since the last `advance_revision()`
  #[inline]
  pub fn check_cancelled(&self) {
    if self.cancelled.load(Ordering::Relaxed) {
      std::panic::panic_any(Cancelled);
    }
  }

  /// Returns true if the query identified by jar_offset and entry_index is currently active on this thread
  #[doc(hidden)]
  #[inline]
  pub fn is_query_active(&self, jar_offset: u32, entry_index: u32) -> bool {
    let dependency = DependencyId {
      jar_offset,
      index: TaggedIndex::new(entry_index),
    };
    DEPENDENCY_ARENA.with(|arena| arena.borrow().is_active(dependency))
  }

  /// Begin tracking a query execution: pushes a dep checkpoint and registers the query as active
  #[doc(hidden)]
  #[inline]
  pub fn begin_query(&self, jar_offset: u32, entry_index: u32) -> QueryExecutionGuard {
    let dependency = DependencyId {
      jar_offset,
      index: TaggedIndex::new(entry_index),
    };
    DEPENDENCY_ARENA.with(|arena| {
      let mut arena = arena.borrow_mut();
      if !arena.push_active(dependency) {
        std::panic::panic_any(QueryCycle {
          jar_offset,
          entry_index,
        });
      }
      arena.enter();
    });
    QueryExecutionGuard {
      dependency,
      latches: self.latches.clone(),
      completed: false,
    }
  }

  /// Yield while waiting on another thread's in-flight query
  #[doc(hidden)]
  #[inline]
  pub fn yield_for_query(&self, dependency: DependencyId) {
    self.latches.yield_on(dependency);
  }

  /// Check if a dependency is still green (hasn't changed since recorded)
  #[inline]
  pub fn green_check_dep(&self, db: &D, dep: &DependencyId, recorded_changed_at: Revision) -> bool {
    let Some(entry) = self.jar_table.get(&dep.jar_offset) else {
      return false;
    };
    match entry.green_check {
      None => true,
      Some(check) => {
        let jar_ptr = unsafe { self.jar_data.add(dep.jar_offset as usize) };
        // SAFETY: db_ptr was submitted as *const D cast to *const u8 for this jar
        let db_ptr = db as *const D as *const u8;
        check(jar_ptr, db_ptr, dep.index, recorded_changed_at)
      }
    }
  }

  /// Record a dependency from a getter read
  /// No-op if not inside a query
  #[doc(hidden)]
  #[inline]
  pub fn record_dependency(&self, dependency: DependencyId, changed_at: Revision) {
    DEPENDENCY_ARENA.with(|arena| arena.borrow_mut().record(dependency, changed_at));
  }

  /// Raw pointer to the start of the jar data block
  #[doc(hidden)]
  #[inline(always)]
  pub fn as_jar_ptr(&self) -> *const u8 {
    self.jar_data
  }

  /// Raw pointer to the start of the jar data block
  #[doc(hidden)]
  #[inline(always)]
  pub fn as_jar_ptr_mut(&mut self) -> *mut u8 {
    self.jar_data
  }
}

impl<D: QueryDatabase> Default for QueryStorage<D> {
  fn default() -> Self {
    Self::new()
  }
}

/// Guard for a single query execution
#[doc(hidden)]
pub struct QueryExecutionGuard {
  dependency: DependencyId,
  latches: crate::tasks::QueryLatches,
  completed: bool,
}

impl QueryExecutionGuard {
  /// Collect recorded deps and deregister the query as active
  pub fn complete(mut self) -> Box<[(DependencyId, Revision)]> {
    self.completed = true;
    let deps = DEPENDENCY_ARENA.with(|arena| {
      let mut arena = arena.borrow_mut();
      arena.pop_active(self.dependency);
      arena.exit()
    });
    self.latches.notify(self.dependency);
    deps
  }
}

impl Drop for QueryExecutionGuard {
  fn drop(&mut self) {
    if !self.completed {
      DEPENDENCY_ARENA.with(|arena| {
        let mut arena = arena.borrow_mut();
        arena.pop_active(self.dependency);
        let _ = arena.exit();
      });
      self.latches.notify(self.dependency);
    }
  }
}

impl<D: QueryDatabase> Drop for QueryStorage<D> {
  fn drop(&mut self) {
    // Drop each jar in reverse offset order
    let mut entries: Vec<(u32, &'static JarDescriptor)> = self
      .jar_table
      .iter()
      .map(|(&offset, &descriptor)| (offset, descriptor))
      .collect();
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.0));

    for (offset, descriptor) in entries {
      // SAFETY: data + offset points to an initialized jar of the right type
      unsafe { (descriptor.drop)(self.jar_data.add(offset as usize)) };
    }

    if self.layout.size() > 0 {
      // SAFETY: data was allocated with this layout
      unsafe { dealloc(self.jar_data, self.layout) };
    }
  }
}
