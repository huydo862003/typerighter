use crate::dependency::DependencyId;
use typedown_types::HashSet;

use super::Revision;

/// Flat arena with checkpoint stack for nested query dep recording
/// Tracks active queries alongside deps so both live in one thread local
#[derive(Default)]
pub(crate) struct DependencyArena {
  dependencies: Vec<(DependencyId, Revision)>,
  checkpoints: Vec<usize>,
  active: HashSet<DependencyId>,
}

impl DependencyArena {
  pub fn new() -> Self {
    Self {
      dependencies: Vec::new(),
      checkpoints: Vec::new(),
      active: HashSet::default(),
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

  /// Snapshot the currently active queries for propagation to parallel subtasks
  pub fn snapshot_active(&self) -> std::sync::Arc<[DependencyId]> {
    self.active.iter().copied().collect()
  }

  /// Insert parent active queries not already present, returning those newly inserted
  pub fn extend_active(&mut self, parent_active: &[DependencyId]) -> Vec<DependencyId> {
    parent_active
      .iter()
      .copied()
      .filter(|dep| self.active.insert(*dep))
      .collect()
  }

  /// Remove previously extended parent active queries
  pub fn remove_active(&mut self, inserted: &[DependencyId]) {
    for dep in inserted {
      self.active.remove(dep);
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
