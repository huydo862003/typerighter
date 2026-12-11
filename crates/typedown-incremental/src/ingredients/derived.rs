use crate::db::QueryDatabase;
use crate::jar::DerivedJar;

pub trait DerivedIngredient<F: Clone> {
  type Database: QueryDatabase;

  fn get_jar(db: &Self::Database) -> &DerivedJar<F>;
}
