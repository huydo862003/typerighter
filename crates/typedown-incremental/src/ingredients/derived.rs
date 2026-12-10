use crate::core::Jar;
use crate::db::QueryDatabase;

pub trait DerivedIngredient {
  type Database: QueryDatabase;

  fn get_jar(db: &Self::Database) -> &Jar;
}
