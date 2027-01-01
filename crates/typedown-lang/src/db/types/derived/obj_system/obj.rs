use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use typedown_incremental::query_derived;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::func::TdFuncObj;
use super::native_func::{FuncKind, NativeFuncKind};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::{get_func_typ, get_string_typ};
use crate::db::types::{FuncSignature, LazyTyp};

/// Top type: `Object` (the universal supertype of all value types)
#[query_derived(TypedownDatabase)]
pub struct TdObjTyp<'db> {}

impl<'db> TdStaticTyp<'db> for TdObjTyp<'db> {
  #[inline]
  fn display_name(&self, _db: &'db TypedownDatabase) -> String {
    "Object".to_string()
  }

  #[inline]
  fn parent_typ(&self, _db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    None
  }

  #[inline]
  fn runtime_vtable(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, TdFuncObj<'db>> {
    let mut result = BTreeMap::new();
    let signature = FuncSignature::new(db, None, vec![], LazyTyp::eager(get_string_typ(db).into()));
    let to_string_fn = TdFuncObj::new(
      db,
      IStr::constant_to_string(),
      signature,
      FuncKind::Native(NativeFuncKind::ToStringMethod),
    );
    result.insert(IStr::constant_to_string(), to_string_fn);
    result
  }

  #[inline]
  fn static_vtable(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, TdTypEnum<'db>> {
    let mut result = BTreeMap::new();
    let signature = FuncSignature::new(db, None, vec![], LazyTyp::eager(get_string_typ(db).into()));
    let func_type = get_func_typ(db, signature).into();
    result.insert(IStr::constant_to_string(), func_type);
    result
  }
}

impl<'db> TdRuntimeObj<'db> for TdObjTyp<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdTypTyp::get(db).into()
  }

  #[inline]
  fn get_owned_field(&self, _db: &'db TypedownDatabase, _key: IStr) -> Option<TdObjEnum<'db>> {
    None
  }

  #[inline]
  fn get_builtin_field(&self, _db: &'db TypedownDatabase, _key: IStr) -> Option<TdObjEnum<'db>> {
    None
  }

  #[inline]
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    self.display_name(db)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db::derived::get_builtin_typs::{get_func_typ, get_obj_typ, get_string_typ};
  use crate::db::{QueryStorage, TypedownDatabase};

  fn make_db() -> TypedownDatabase {
    TypedownDatabase {
      storage: QueryStorage::default(),
    }
  }

  /* vtable field lookup */

  // obj type exposes to_string as a () -> string func type
  #[test]
  fn obj_typ_should_expose_to_string_as_func_type() {
    let db = make_db();
    let obj_typ = get_obj_typ(&db);

    let to_string_typ = obj_typ
      .lookup_field_typ(&db, IStr::constant_to_string())
      .unwrap();
    let expected_signature = FuncSignature::new(
      &db,
      None,
      vec![],
      LazyTyp::eager(get_string_typ(&db).into()),
    );
    let expected_func_typ: TdTypEnum = get_func_typ(&db, expected_signature).into();

    assert_eq!(to_string_typ, expected_func_typ);
  }
}
