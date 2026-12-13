use crossbeam_utils::sync::WaitGroup;

/// Tracks in-flight requests so callers can wait for all to complete before shutdown
#[derive(Clone)]
pub struct RequestBarrier {
  wait_group: WaitGroup,
}

impl RequestBarrier {
  pub fn new() -> Self {
    Self {
      wait_group: WaitGroup::new(),
    }
  }

  /// Spawn a task on the worker pool and track it
  pub fn spawn(&self, task: impl FnOnce() + Send + 'static) {
    let wait_group = self.wait_group.clone();
    typedown_incremental::tasks::spawn(move || {
      let _wait_group = wait_group;
      task();
    });
  }

  /// Block until all tracked tasks have completed
  pub fn wait(self) {
    self.wait_group.wait();
  }
}
