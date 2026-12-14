use std::hash::Hash;

use crate::db::QueryDatabase;
use crate::jar::QueryJar;

pub trait QueryIngredient<K: Clone + Hash + PartialEq + Eq, V: Clone + PartialEq> {
  type Database: QueryDatabase;

  fn get_jar(db: &Self::Database) -> &QueryJar<K, V>;
}
