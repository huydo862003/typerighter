use typedown_incremental::QueryDependencyId;
use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::get_icon_typ;

#[query_derived(TypedownDatabase)]
pub struct TdIconTyp<'db> {}

impl<'db> TdRuntimeObj<'db> for TdIconTyp<'db> {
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
    "@builtin::icon".to_string()
  }
}

impl<'db> TdStaticTyp<'db> for TdIconTyp<'db> {
  #[inline]
  fn display_name(&self, _db: &'db TypedownDatabase) -> String {
    "icon".to_string()
  }

  #[inline]
  fn runtime_typ(&self, _db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    Some((*self).into())
  }
}

impl<'db> TdIconTyp<'db> {
  #[inline]
  pub fn get(db: &'db TypedownDatabase) -> TdIconTyp<'db> {
    get_icon_typ(db)
  }
}

#[query_derived(TypedownDatabase)]
pub struct TdIconObj<'db> {
  pub name: IStr,
  pub lucide_name: IStr,
}

impl<'db> TdRuntimeObj<'db> for TdIconObj<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdIconTyp::get(db).into()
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
    self.get_typ(db).source_path(db)
  }

  #[inline]
  fn to_display_string(&self, db: &'db TypedownDatabase) -> String {
    self.value(db).name.as_str().to_string()
  }

  #[inline]
  fn eq(&self, db: &'db TypedownDatabase, other: &TdObjEnum<'db>) -> bool {
    if let TdObjEnum::TdIconObj(other) = other {
      self.value(db).name == other.value(db).name
    } else {
      self.as_id() == other.as_id()
    }
  }
}
