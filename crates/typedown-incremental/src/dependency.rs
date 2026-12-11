use crate::core::TaggedIndex;

/// Identifies a dependency recorded during query execution
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DependencyId {
  /// Byte offset of the jar in QueryStorage
  pub jar_offset: u32,
  /// Tagged index of the entry within the jar
  pub index: TaggedIndex,
}

pub trait QueryDependencyId {
  fn as_id(&self) -> DependencyId;
}
