use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::{get_blob_typ, get_string_typ};
use crate::db::types::{AssetKind, File, TdStringObj};

#[query_derived(TypedownDatabase)]
pub struct TdBlobTyp<'db> {}

impl<'db> TdRuntimeObj<'db> for TdBlobTyp<'db> {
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
    "@builtin::blob".to_string()
  }
}

impl<'db> TdStaticTyp<'db> for TdBlobTyp<'db> {
  #[inline]
  fn display_name(&self, _db: &'db TypedownDatabase) -> String {
    "blob".to_string()
  }

  #[inline]
  fn runtime_typ(&self, _db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    Some((*self).into())
  }

  #[inline]
  fn get_owned_field_typ(&self, db: &'db TypedownDatabase, name: IStr) -> Option<TdTypEnum<'db>> {
    match name {
      n if n == IStr::constant_format() => Some(get_string_typ(db).into()),
      _ => None,
    }
  }
}

impl<'db> TdBlobTyp<'db> {
  #[inline]
  pub fn get(db: &'db TypedownDatabase) -> TdBlobTyp<'db> {
    get_blob_typ(db)
  }
}

#[query_derived(TypedownDatabase)]
pub struct TdBlobObj<'db> {
  asset_kind: AssetKind,
  file: File,
}

impl<'db> TdRuntimeObj<'db> for TdBlobObj<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdBlobTyp::get(db).into()
  }

  #[inline]
  fn get_owned_field(&self, db: &'db TypedownDatabase, key: IStr) -> Option<TdObjEnum<'db>> {
    match key {
      k if k == IStr::constant_format() => {
        Some(TdStringObj::new(db, self.value(db).asset_kind.as_format_str()).into())
      }
      _ => None,
    }
  }

  #[inline]
  fn get_builtin_field(&self, _db: &'db TypedownDatabase, _key: IStr) -> Option<TdObjEnum<'db>> {
    None
  }

  #[inline]
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    self.get_typ(db).source_path(db)
  }
}
