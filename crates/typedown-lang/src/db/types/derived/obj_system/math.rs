use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::get_math_typ;
use crate::db::types::Project;

#[query_derived(TypedownDatabase)]
pub struct TdMathTyp<'db> {}

impl<'db> TdRuntimeObj<'db> for TdMathTyp<'db> {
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
    "@builtin::math".to_string()
  }
}

impl<'db> TdStaticTyp<'db> for TdMathTyp<'db> {
  #[inline]
  fn display_name(&self, _db: &'db TypedownDatabase) -> String {
    "math".to_string()
  }

  #[inline]
  fn runtime_typ(&self, _db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    Some((*self).into())
  }

  #[inline]
  fn construct(
    &self,
    _db: &'db TypedownDatabase,
    _project: Project,
    args: Vec<TdObjEnum<'db>>,
  ) -> Option<TdObjEnum<'db>> {
    let arg = args.into_iter().next()?;
    arg.as_td_math_obj()?;
    Some(arg)
  }
}

impl<'db> TdMathTyp<'db> {
  #[inline]
  pub fn get(db: &'db TypedownDatabase) -> TdMathTyp<'db> {
    get_math_typ(db)
  }
}

#[query_derived(TypedownDatabase)]
pub struct TdMathObj<'db> {
  pub value: IStr,
}

impl<'db> TdRuntimeObj<'db> for TdMathObj<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdMathTyp::get(db).into()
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
    format!("${}$", self.value(db).value.as_str())
  }
}
