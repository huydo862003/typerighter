use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::get_string_typ;
use crate::db::types::typecheck::make_nullable;
use crate::db::types::{LazyTyp, PropertyDescriptor, TdSchemaTyp};

#[query_derived(TypedownDatabase)]
pub fn get_schema_meta_builtin_field_typ<'db>(db: &'db TypedownDatabase) -> TdSchemaTyp<'db> {
  let string_typ = get_string_typ(db).into();
  let optional_string = LazyTyp::eager(make_nullable(db, string_typ));

  let fields = BTreeMap::from([
    (
      IStr::constant_title(),
      PropertyDescriptor {
        field_typ: optional_string.clone(),
        default_value: None,
        computed_func: None,
      },
    ),
    (
      IStr::constant_description(),
      PropertyDescriptor {
        field_typ: optional_string.clone(),
        default_value: None,
        computed_func: None,
      },
    ),
    (
      IStr::constant_image(),
      PropertyDescriptor {
        field_typ: optional_string.clone(),
        default_value: None,
        computed_func: None,
      },
    ),
    (
      IStr::constant_lang(),
      PropertyDescriptor {
        field_typ: optional_string,
        default_value: None,
        computed_func: None,
      },
    ),
  ]);

  TdSchemaTyp::new(
    db,
    IStr::constant_builtin_meta(),
    BTreeMap::new(),
    fields,
    BTreeMap::new(),
    None,
    None,
  )
}
