use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::{get_bool_typ, get_true};
use crate::db::types::{LazyTyp, PropertyDescriptor, TdObjEnum, TdSchemaTyp};

#[query_derived(TypedownDatabase)]
pub fn get_schema_ssg_builtin_field_typ<'db>(db: &'db TypedownDatabase) -> TdSchemaTyp<'db> {
  let bool_typ = LazyTyp::eager(get_bool_typ(db).get().into());
  let default_true: TdObjEnum = get_true(db).get().into();

  let fields = BTreeMap::from([
    (
      IStr::new("show_in_sidebar"),
      PropertyDescriptor {
        field_typ: bool_typ.clone(),
        default_value: Some(default_true.clone()),
        computed_func: None,
      },
    ),
    (
      IStr::new("show_in_search"),
      PropertyDescriptor {
        field_typ: bool_typ.clone(),
        default_value: Some(default_true.clone()),
        computed_func: None,
      },
    ),
    (
      IStr::new("crawlable"),
      PropertyDescriptor {
        field_typ: bool_typ,
        default_value: Some(default_true),
        computed_func: None,
      },
    ),
  ]);

  TdSchemaTyp::new(
    db,
    "_ssg".to_string(),
    BTreeMap::new(),
    fields,
    BTreeMap::new(),
    None,
    None,
  )
}
