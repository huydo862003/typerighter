use std::hash::Hash;

use crate::db::QueryDatabase;
use crate::jar::InternedJar;

pub trait InternedIngredient<F: Clone + Hash + PartialEq + Eq> {
  type Database: QueryDatabase;

  fn get_jar(db: &Self::Database) -> &InternedJar<F>;
}
