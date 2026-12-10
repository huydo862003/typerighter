use crate::db::QueryDatabase;

pub trait InputIngredient {
  type Database: QueryDatabase;
}
