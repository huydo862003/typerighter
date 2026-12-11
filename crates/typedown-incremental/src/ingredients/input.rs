use std::hash::Hash;

use crate::db::QueryDatabase;
use crate::jar::InputJar;

pub trait InputIngredient<F: Clone + Hash + PartialEq + Eq> {
  type Database: QueryDatabase;

  fn get_jar(db: &Self::Database) -> &InputJar<F>;
}
