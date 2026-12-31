use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use typedown_incremental::query_derived;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::{get_bool_typ, get_number_typ, get_string_typ};
use crate::db::types::{CallTypResult, FuncSignature, LazyTyp, LitValue};

#[query_derived(TypedownDatabase)]
pub struct TdLitTyp<'db> {
  pub value: LitValue<'db>,
}

impl<'db> TdRuntimeObj<'db> for TdLitTyp<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdTypTyp::get(db).into()
  }

  #[inline]
  fn get_owned_field(&self, _db: &'db TypedownDatabase, _key: &str) -> Option<TdObjEnum<'db>> {
    None
  }

  #[inline]
  fn get_builtin_field(&self, _db: &'db TypedownDatabase, _key: &str) -> Option<TdObjEnum<'db>> {
    None
  }

  #[inline]
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    self.display_name(db)
  }
}

impl<'db> TdStaticTyp<'db> for TdLitTyp<'db> {
  #[inline]
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    match &self.value(db).value {
      LitValue::String(string) => format!("\"{}\"", string),
      LitValue::Number(number) => number.clone(),
      LitValue::Bool(bool) => bool.to_string(),
      LitValue::Typ(typ) => format!("literal<{}>", typ.display_name(db)),
    }
  }

  #[inline]
  fn runtime_typ(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    Some(self.underlying_typ(db))
  }

  #[inline]
  fn static_vtable(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, TdTypEnum<'db>> {
    self.underlying_typ(db).static_vtable(db)
  }

  #[inline]
  fn get_fields(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, LazyTyp<'db>> {
    self.underlying_typ(db).get_fields(db)
  }

  #[inline]
  fn lookup_field_typ(&self, db: &'db TypedownDatabase, name: &str) -> Option<TdTypEnum<'db>> {
    self.underlying_typ(db).lookup_field_typ(db, name)
  }

  #[inline]
  fn index_typ(
    &self,
    db: &'db TypedownDatabase,
    key_type: &TdTypEnum<'db>,
  ) -> Option<FuncSignature<'db>> {
    self.underlying_typ(db).index_typ(db, key_type)
  }

  #[inline]
  fn call_typ(
    &self,
    db: &'db TypedownDatabase,
    arg_typs: Vec<TdTypEnum<'db>>,
  ) -> CallTypResult<'db> {
    self.underlying_typ(db).call_typ(db, arg_typs)
  }
}

impl<'db> TdLitTyp<'db> {
  #[inline]
  pub fn underlying_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    match &self.value(db).value {
      LitValue::String(_) => get_string_typ(db).get().into(),
      LitValue::Number(_) => get_number_typ(db).get().into(),
      LitValue::Bool(_) => get_bool_typ(db).get().into(),
      LitValue::Typ(typ) => typ.get_typ(db),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db::derived::get_builtin_typs::{get_lit_typ, get_obj_typ};
  use crate::db::{QueryStorage, TypedownDatabase};

  fn make_db() -> TypedownDatabase {
    TypedownDatabase {
      storage: QueryStorage::default(),
    }
  }

  /* delegation to underlying type */

  // lit typ forwards vtable and field lookups to the underlying primitive type
  #[test]
  fn lit_typ_should_delegate_static_operations_to_underlying_type() {
    let db = make_db();
    let lit_string = get_lit_typ(&db, LitValue::String("hello".to_string())).get();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();

    assert_eq!(
      lit_string.parent_typ(&db),
      Some(get_obj_typ(&db).get().into())
    );
    assert_eq!(lit_string.static_vtable(&db), string_typ.static_vtable(&db));
    assert_eq!(
      lit_string.lookup_field_typ(&db, "nonexistent"),
      string_typ.lookup_field_typ(&db, "nonexistent")
    );
  }
}
