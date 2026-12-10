use crate::db::QueryDatabase;

pub trait DerivedIngredient {
  type Database: QueryDatabase;
}
