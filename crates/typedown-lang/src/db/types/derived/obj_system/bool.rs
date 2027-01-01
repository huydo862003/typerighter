use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::{get_bool_typ, get_false, get_true};
use crate::db::types::Project;

#[query_derived(TypedownDatabase)]
pub struct TdBoolTyp<'db> {}

impl<'db> TdRuntimeObj<'db> for TdBoolTyp<'db> {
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
    "@builtin::boolean".to_string()
  }
}

impl<'db> TdStaticTyp<'db> for TdBoolTyp<'db> {
  #[inline]
  fn display_name(&self, _db: &'db TypedownDatabase) -> String {
    "boolean".to_string()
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
    arg.as_td_bool_obj()?;
    Some(arg)
  }
}

impl<'db> TdBoolTyp<'db> {
  #[inline]
  pub fn get(db: &'db TypedownDatabase) -> TdBoolTyp<'db> {
    get_bool_typ(db)
  }
}

#[query_derived(TypedownDatabase)]
pub struct TdBoolObj<'db> {
  pub value: bool,
}

impl<'db> TdRuntimeObj<'db> for TdBoolObj<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdBoolTyp::get(db).into()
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
    self.value(db).value.to_string()
  }
}

impl<'db> TdBoolObj<'db> {
  #[inline]
  pub fn get_true(db: &'db TypedownDatabase) -> TdBoolObj<'db> {
    get_true(db)
  }

  #[inline]
  pub fn get_false(db: &'db TypedownDatabase) -> TdBoolObj<'db> {
    get_false(db)
  }
}
