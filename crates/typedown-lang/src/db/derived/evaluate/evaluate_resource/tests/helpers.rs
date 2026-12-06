use crate::db::TypedownDatabase;
use crate::db::types::{TdObjEnum, TdRuntimeObj};

pub(super) fn get_number_field(db: &TypedownDatabase, obj: &TdObjEnum, field: &str) -> f64 {
  let field_obj = obj.get_owned_field(db, field).expect("should have field");
  let number = field_obj.as_td_number_obj().expect("should be TdNumObj");
  number.value(db)
}

pub(super) fn get_bool_field(db: &TypedownDatabase, obj: &TdObjEnum, field: &str) -> bool {
  let field_obj = obj.get_owned_field(db, field).expect("should have field");
  let bool = field_obj.as_td_bool_obj().expect("should be TdBoolObj");
  bool.value(db)
}
