pub mod derived;
pub mod types;
pub mod utils;

pub use typedown_incremental::QueryStorage;
use typedown_incremental::query_db;

#[query_db]
pub struct TypedownDatabase {
  pub storage: typedown_incremental::QueryStorage<TypedownDatabase>,
}
