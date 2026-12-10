use std::hash::Hash;

use crate::core::Jar;
use crate::db::QueryDatabase;

pub trait DerivedIngredient<F: Clone + Hash + PartialEq + Eq> {
  type Database: QueryDatabase;

  fn get_jar(db: &Self::Database) -> &Jar<F>;
}
