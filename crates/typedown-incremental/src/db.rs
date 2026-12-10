use crate::storage::QueryStorage;

pub trait QueryDatabase {
  type Storage: QueryStorage;
}
