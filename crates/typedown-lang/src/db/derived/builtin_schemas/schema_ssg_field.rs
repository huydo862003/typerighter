use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::{get_bool_typ, get_true};
use crate::db::types::{LazyTyp, PropertyDescriptor, TdObjEnum, TdSchemaTyp};

#[query_derived(TypedownDatabase)]
pub fn get_schema_ssg_builtin_field_typ<'db>(db: &'db TypedownDatabase) -> TdSchemaTyp<'db> {
  let bool_typ = LazyTyp::eager(get_bool_typ(db).into());
  let default_true: TdObjEnum = get_true(db).into();

  let fields = BTreeMap::from([
    (
      IStr::constant_show_in_sidebar(),
      PropertyDescriptor {
        field_typ: bool_typ.clone(),
        default_value: Some(default_true.clone()),
        computed_func: None,
      },
    ),
    (
      IStr::constant_show_in_search(),
      PropertyDescriptor {
        field_typ: bool_typ.clone(),
        default_value: Some(default_true.clone()),
        computed_func: None,
      },
    ),
    (
      IStr::constant_crawlable(),
      PropertyDescriptor {
        field_typ: bool_typ,
        default_value: Some(default_true),
        computed_func: None,
      },
    ),
  ]);

  TdSchemaTyp::new(
    db,
    IStr::constant_builtin_ssg(),
    BTreeMap::new(),
    fields,
    BTreeMap::new(),
    None,
    None,
  )
}
