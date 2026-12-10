use crate::storage::QueryStorage;

pub trait QueryDatabase {
  fn storage(&self) -> &QueryStorage;
}
