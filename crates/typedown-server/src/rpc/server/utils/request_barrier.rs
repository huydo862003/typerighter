use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};

/// Tracks in-flight requests so callers can wait for all to complete before shutdown
#[derive(Clone)]
pub struct RequestBarrier {
  inner: Arc<Inner>,
}

struct Inner {
  count: AtomicUsize,
  // Only used for blocking in wait()
  wake: Mutex<()>,
  zero: Condvar,
}

impl RequestBarrier {
  pub fn new() -> Self {
    Self {
      inner: Arc::new(Inner {
        count: AtomicUsize::new(0),
        wake: Mutex::new(()),
        zero: Condvar::new(),
      }),
    }
  }

  /// Spawn a task on the global rayon pool and track it
  pub fn spawn(&self, task: impl FnOnce() + Send + 'static) {
    self.inner.count.fetch_add(1, Ordering::AcqRel);
    let inner = Arc::clone(&self.inner);
    rayon::spawn(move || {
      task();
      if inner.count.fetch_sub(1, Ordering::AcqRel) == 1 {
        let _guard = inner.wake.lock().unwrap();
        inner.zero.notify_all();
      }
    });
  }

  /// Block until all tracked tasks have completed
  pub fn wait(&self) {
    let mut guard = self.inner.wake.lock().unwrap();
    while self.inner.count.load(Ordering::Acquire) > 0 {
      guard = self.inner.zero.wait(guard).unwrap();
    }
  }
}
