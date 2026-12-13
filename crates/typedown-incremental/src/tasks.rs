//! Thread-local-safe parallel task execution layered on top of `rayon`

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crossbeam_utils::sync::{Parker, Unparker};

use crate::DependencyId;
use crate::storage::DEPENDENCY_ARENA;
pub use rayon::spawn;

/// Per-storage latches for waking threads waiting on in-flight queries
#[derive(Clone, Default)]
pub(crate) struct QueryLatches {
  inner: Arc<Mutex<HashMap<DependencyId, Vec<Unparker>>>>,
}

impl QueryLatches {
  /// Wake any threads waiting on `dependency`
  pub(crate) fn notify(&self, dependency: DependencyId) {
    let waiters = self.inner.lock().unwrap().remove(&dependency);
    if let Some(waiters) = waiters {
      for unparker in waiters {
        unparker.unpark();
      }
    }
  }

  /// Yield to rayon (if on a worker thread) or park until `dependency` completes
  pub(crate) fn yield_on(&self, dependency: DependencyId) {
    let park_on_key = || {
      let parker = Parker::new();
      self
        .inner
        .lock()
        .unwrap()
        .entry(dependency)
        .or_default()
        .push(parker.unparker().clone());
      parker.park_timeout(Duration::from_millis(1));
    };

    if rayon::current_thread_index().is_some() {
      let saved = DEPENDENCY_ARENA.with(|arena| std::mem::take(&mut *arena.borrow_mut()));
      #[cfg(not(target_arch = "wasm32"))]
      let yielded = stacker::maybe_grow(64 * 1024, 1024 * 1024, rayon::yield_now);
      #[cfg(target_arch = "wasm32")]
      let yielded = rayon::yield_now();
      DEPENDENCY_ARENA.with(|arena| *arena.borrow_mut() = saved);
      if yielded != Some(rayon::Yield::Executed) {
        park_on_key();
      }
    } else {
      park_on_key();
    }
  }
}

/// Initialize the global worker pool with a custom stack size
pub fn init_task_pool(stack_size: usize) {
  let _ = rayon::ThreadPoolBuilder::new()
    .stack_size(stack_size)
    .build_global();
}

pub mod iter {
  use crate::{DependencyId, Revision};

  use super::*;
  use rayon::iter::{IntoParallelIterator as RayonIntoParIter, ParallelIterator as RayonParIter};

  pub struct TaskParIter<I> {
    inner: I,
    parent_active: std::sync::Arc<[DependencyId]>,
  }

  /// Conversion trait into a dependency-tracking parallel iterator
  pub trait IntoParallelIterator: Sized {
    /// Item type yielded by the parallel iterator
    type Item: Send;
    /// Underlying `rayon` parallel iterator type
    type Iter: RayonParIter<Item = Self::Item>;
    /// Convert `self` into a `TaskParIter`
    fn into_par_iter(self) -> TaskParIter<Self::Iter>;
  }

  impl<T: RayonIntoParIter> IntoParallelIterator for T {
    type Item = T::Item;
    type Iter = T::Iter;
    fn into_par_iter(self) -> TaskParIter<Self::Iter> {
      let parent_active = DEPENDENCY_ARENA.with(|arena| arena.borrow().snapshot_active());
      TaskParIter {
        inner: RayonIntoParIter::into_par_iter(self),
        parent_active,
      }
    }
  }

  /// Parallel iterator trait that forwards recorded dependencies back to the caller
  pub trait ParallelIterator: Sized {
    /// Item type yielded by this iterator
    type Item: Send;

    /// Map each item in parallel
    fn map<R, F>(self, f: F) -> TaskParMap<Self, F>
    where
      R: Send,
      F: Fn(Self::Item) -> R + Sync + Send;

    /// Filter and map each item in parallel
    fn filter_map<R, F>(self, f: F) -> TaskParFilterMap<Self, F>
    where
      R: Send,
      F: Fn(Self::Item) -> Option<R> + Sync + Send;

    /// Flat-map each item into a parallel iterator
    fn flat_map<PI, F>(self, f: F) -> TaskParFlatMap<Self, F>
    where
      PI: RayonIntoParIter,
      F: Fn(Self::Item) -> PI + Sync + Send;

    /// Filter items in parallel by a predicate
    fn filter<P>(self, predicate: P) -> TaskParFilter<Self, P>
    where
      P: Fn(&Self::Item) -> bool + Sync + Send;

    /// Collect all items into a collection
    fn collect<C>(self) -> C
    where
      C: FromIterator<Self::Item>;
  }

  impl<I: RayonParIter> ParallelIterator for TaskParIter<I> {
    type Item = I::Item;

    fn map<R, F>(self, f: F) -> TaskParMap<Self, F>
    where
      R: Send,
      F: Fn(Self::Item) -> R + Sync + Send,
    {
      TaskParMap {
        iter: self,
        callback: f,
      }
    }

    fn filter_map<R, F>(self, f: F) -> TaskParFilterMap<Self, F>
    where
      R: Send,
      F: Fn(Self::Item) -> Option<R> + Sync + Send,
    {
      TaskParFilterMap {
        iter: self,
        callback: f,
      }
    }

    fn flat_map<PI, F>(self, f: F) -> TaskParFlatMap<Self, F>
    where
      PI: RayonIntoParIter,
      F: Fn(Self::Item) -> PI + Sync + Send,
    {
      TaskParFlatMap {
        iter: self,
        callback: f,
      }
    }

    fn filter<P>(self, predicate: P) -> TaskParFilter<Self, P>
    where
      P: Fn(&Self::Item) -> bool + Sync + Send,
    {
      TaskParFilter {
        iter: self,
        predicate,
      }
    }

    fn collect<C>(self) -> C
    where
      C: FromIterator<Self::Item>,
    {
      let items: Vec<Self::Item> = RayonParIter::collect(self.inner);
      items.into_iter().collect()
    }
  }

  /// RAII guard that enters a dependency scope on a worker thread and exits on completion or drop
  struct ParSubtaskScopeGuard {
    completed: bool,
    inserted_active: Vec<DependencyId>,
  }

  impl ParSubtaskScopeGuard {
    fn enter(parent_active: &[DependencyId]) -> Self {
      let inserted_active = DEPENDENCY_ARENA.with(|arena| {
        let mut arena = arena.borrow_mut();
        arena.enter();
        arena.extend_active(parent_active)
      });
      Self {
        completed: false,
        inserted_active,
      }
    }

    fn complete(mut self) -> Box<[(DependencyId, Revision)]> {
      self.completed = true;
      DEPENDENCY_ARENA.with(|arena| {
        let mut arena = arena.borrow_mut();
        arena.remove_active(&self.inserted_active);
        arena.exit()
      })
    }
  }

  impl Drop for ParSubtaskScopeGuard {
    fn drop(&mut self) {
      if !self.completed {
        DEPENDENCY_ARENA.with(|arena| {
          let mut arena = arena.borrow_mut();
          arena.remove_active(&self.inserted_active);
          let _ = arena.exit();
        });
      }
    }
  }

  /// Parallel `map` combinator that forwards sub-task dependencies
  pub struct TaskParMap<I, F> {
    iter: I,
    callback: F,
  }

  impl<I, R, F> TaskParMap<TaskParIter<I>, F>
  where
    I: RayonParIter,
    R: Send,
    F: Fn(I::Item) -> R + Sync + Send,
  {
    pub fn collect<C>(self) -> C
    where
      C: FromIterator<R>,
    {
      let callback = self.callback;
      let parent_active = self.iter.parent_active;
      let results: Vec<_> = RayonParIter::collect(RayonParIter::map(self.iter.inner, |item| {
        let guard = ParSubtaskScopeGuard::enter(&parent_active);
        let result = callback(item);
        (result, guard.complete())
      }));
      results
        .into_iter()
        .map(|(result, dependencies)| {
          DEPENDENCY_ARENA.with(|arena| {
            let mut arena = arena.borrow_mut();
            for &(dependency, revision) in &*dependencies {
              arena.record(dependency, revision);
            }
          });
          result
        })
        .collect()
    }
  }

  /// Parallel `filter_map` combinator that forwards sub-task dependencies
  pub struct TaskParFilterMap<I, F> {
    iter: I,
    callback: F,
  }

  impl<I, R, F> TaskParFilterMap<TaskParIter<I>, F>
  where
    I: RayonParIter,
    R: Send,
    F: Fn(I::Item) -> Option<R> + Sync + Send,
  {
    pub fn collect<C>(self) -> C
    where
      C: FromIterator<R>,
    {
      let callback = self.callback;
      let parent_active = self.iter.parent_active;
      let results: Vec<_> = RayonParIter::collect(RayonParIter::map(self.iter.inner, |item| {
        let guard = ParSubtaskScopeGuard::enter(&parent_active);
        let result = callback(item);
        (result, guard.complete())
      }));
      results
        .into_iter()
        .filter_map(|(result, dependencies)| {
          DEPENDENCY_ARENA.with(|arena| {
            let mut arena = arena.borrow_mut();
            for &(dependency, revision) in &*dependencies {
              arena.record(dependency, revision);
            }
          });
          result
        })
        .collect()
    }
  }
  /// Parallel `flat_map` combinator that forwards sub-task dependencies
  pub struct TaskParFlatMap<I, F> {
    iter: I,
    callback: F,
  }

  impl<I, PI, F> TaskParFlatMap<TaskParIter<I>, F>
  where
    I: RayonParIter,
    PI: RayonIntoParIter,
    F: Fn(I::Item) -> PI + Sync + Send,
  {
    pub fn collect<C>(self) -> C
    where
      C: FromIterator<PI::Item>,
    {
      let callback = self.callback;
      let parent_active = self.iter.parent_active;
      let results: Vec<_> = RayonParIter::collect(RayonParIter::map(self.iter.inner, |item| {
        let guard = ParSubtaskScopeGuard::enter(&parent_active);
        let result: Vec<PI::Item> =
          RayonParIter::collect(RayonIntoParIter::into_par_iter(callback(item)));
        (result, guard.complete())
      }));
      results
        .into_iter()
        .flat_map(|(result, dependencies)| {
          DEPENDENCY_ARENA.with(|arena| {
            let mut arena = arena.borrow_mut();
            for &(dependency, revision) in &*dependencies {
              arena.record(dependency, revision);
            }
          });
          result
        })
        .collect()
    }
  }

  /// Parallel `filter` combinator
  pub struct TaskParFilter<I, P> {
    iter: I,
    predicate: P,
  }

  impl<I, P> TaskParFilter<TaskParIter<I>, P>
  where
    I: RayonParIter,
    P: Fn(&I::Item) -> bool + Sync + Send,
  {
    pub fn map<R, F>(self, callback: F) -> TaskParFilterMapImpl<I, P, F>
    where
      R: Send,
      F: Fn(I::Item) -> R + Sync + Send,
    {
      TaskParFilterMapImpl {
        iter: self.iter.inner,
        parent_active: self.iter.parent_active,
        predicate: self.predicate,
        callback,
      }
    }

    pub fn collect<C>(self) -> C
    where
      C: FromIterator<I::Item>,
    {
      self.map(|item| item).collect()
    }
  }

  /// Parallel `filter().map()` combinator that forwards sub-task dependencies
  pub struct TaskParFilterMapImpl<I, P, F> {
    iter: I,
    parent_active: std::sync::Arc<[DependencyId]>,
    predicate: P,
    callback: F,
  }

  impl<I, P, R, F> TaskParFilterMapImpl<I, P, F>
  where
    I: RayonParIter,
    P: Fn(&I::Item) -> bool + Sync + Send,
    R: Send,
    F: Fn(I::Item) -> R + Sync + Send,
  {
    pub fn collect<C>(self) -> C
    where
      C: FromIterator<R>,
    {
      let predicate = self.predicate;
      let callback = self.callback;
      let parent_active = self.parent_active;
      let results: Vec<_> = RayonParIter::collect(RayonParIter::map(self.iter, |item| {
        let guard = ParSubtaskScopeGuard::enter(&parent_active);
        let result = if predicate(&item) {
          Some(callback(item))
        } else {
          None
        };
        (result, guard.complete())
      }));
      results
        .into_iter()
        .filter_map(|(result, dependencies)| {
          DEPENDENCY_ARENA.with(|arena| {
            let mut arena = arena.borrow_mut();
            for &(dependency, revision) in &*dependencies {
              arena.record(dependency, revision);
            }
          });
          result
        })
        .collect()
    }
  }
}
