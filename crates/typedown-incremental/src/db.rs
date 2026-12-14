use crate::storage::QueryStorage;

pub trait QueryDatabase: Sized + 'static {
  fn storage(&self) -> &QueryStorage<Self>;
  fn storage_mut(&mut self) -> &mut QueryStorage<Self>;
}
