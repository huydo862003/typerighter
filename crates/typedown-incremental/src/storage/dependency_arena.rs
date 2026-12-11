use std::collections::HashSet;

use crate::dependency::DependencyId;

use super::Revision;

/// Flat arena with checkpoint stack for nested query dep recording
/// Tracks active queries alongside deps so both live in one thread local
pub(super) struct DependencyArena {
  dependencies: Vec<(DependencyId, Revision)>,
  checkpoints: Vec<usize>,
  active: HashSet<DependencyId>,
}

impl DependencyArena {
  pub fn new() -> Self {
    Self {
      dependencies: Vec::new(),
      checkpoints: Vec::new(),
      active: HashSet::new(),
    }
  }

  pub fn enter(&mut self) {
    self.checkpoints.push(self.dependencies.len());
  }

  pub fn exit(&mut self) -> Box<[(DependencyId, Revision)]> {
    let start = self.checkpoints.pop().unwrap_or(0);
    let result = self.dependencies[start..].to_vec().into_boxed_slice();
    self.dependencies.truncate(start);
    result
  }

  #[inline]
  pub fn record(&mut self, dependency: DependencyId, changed_at: Revision) {
    if !self.checkpoints.is_empty() {
      self.dependencies.push((dependency, changed_at));
    }
  }

  /// Returns false if the query was already active (cycle detected)
  #[inline]
  pub fn push_active(&mut self, dependency: DependencyId) -> bool {
    self.active.insert(dependency)
  }

  #[inline]
  pub fn pop_active(&mut self, dependency: DependencyId) {
    self.active.remove(&dependency);
  }

  #[inline]
  pub fn is_active(&self, dependency: DependencyId) -> bool {
    self.active.contains(&dependency)
  }
}
