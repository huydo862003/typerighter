use crate::db::QueryDatabase;

pub trait QueryIngredient {
  type Database: QueryDatabase;
}
