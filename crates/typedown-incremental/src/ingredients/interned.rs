use crate::db::QueryDatabase;

pub trait InternedIngredient {
  type Database: QueryDatabase;
}
