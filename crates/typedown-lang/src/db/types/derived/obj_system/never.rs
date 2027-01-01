use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::get_never_typ;
use crate::db::types::{CallTypResult, FuncSignature, LazyTyp};

#[query_derived(TypedownDatabase)]
pub struct TdNeverTyp<'db> {}

impl<'db> TdRuntimeObj<'db> for TdNeverTyp<'db> {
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
  fn source_path(&self, _db: &'db TypedownDatabase) -> String {
    "@builtin::never".to_string()
  }
}

impl<'db> TdStaticTyp<'db> for TdNeverTyp<'db> {
  #[inline]
  fn display_name(&self, _db: &'db TypedownDatabase) -> String {
    "never".to_string()
  }

  #[inline]
  fn lookup_field_typ(&self, db: &'db TypedownDatabase, _name: IStr) -> Option<TdTypEnum<'db>> {
    Some(get_never_typ(db).into())
  }

  #[inline]
  fn index_typ(
    &self,
    db: &'db TypedownDatabase,
    key_typ: &TdTypEnum<'db>,
  ) -> Option<FuncSignature<'db>> {
    Some(FuncSignature::new(
      db,
      None,
      vec![LazyTyp::eager(key_typ.clone())],
      LazyTyp::eager(get_never_typ(db).into()),
    ))
  }

  #[inline]
  fn call_typ(
    &self,
    db: &'db TypedownDatabase,
    arg_typs: Vec<TdTypEnum<'db>>,
  ) -> CallTypResult<'db> {
    CallTypResult {
      signature: Some(FuncSignature::new(
        db,
        None,
        arg_typs.into_iter().map(LazyTyp::eager).collect(),
        LazyTyp::eager(get_never_typ(db).into()),
      )),
      diagnostics: vec![],
    }
  }
}

impl<'db> TdNeverTyp<'db> {
  #[inline]
  pub fn get(db: &'db TypedownDatabase) -> TdNeverTyp<'db> {
    get_never_typ(db)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db::derived::get_builtin_typs::get_number_typ;
  use crate::db::{QueryStorage, TypedownDatabase};

  fn make_db() -> TypedownDatabase {
    TypedownDatabase {
      storage: QueryStorage::default(),
    }
  }

  #[test]
  fn never_typ_operations_always_return_never() {
    let db = make_db();
    let never_typ = TdNeverTyp::get(&db);
    let never_enum: TdTypEnum = never_typ.into();

    // field lookup returns never
    assert_eq!(
      never_typ.lookup_field_typ(&db, IStr::new("any_field")),
      Some(never_enum.clone())
    );

    // index type returns signature returning never
    let number_typ: TdTypEnum = get_number_typ(&db).into();
    let index_signature = never_typ.index_typ(&db, &number_typ).unwrap();
    assert_eq!(
      index_signature.value(&db).ret.clone().resolve(&db),
      Some(never_enum.clone())
    );

    // call type returns signature returning never
    let call_result = never_typ.call_typ(&db, vec![number_typ]);
    assert!(call_result.diagnostics.is_empty());
    assert_eq!(
      call_result
        .signature
        .unwrap()
        .value(&db)
        .ret
        .clone()
        .resolve(&db),
      Some(never_enum)
    );
  }
}
