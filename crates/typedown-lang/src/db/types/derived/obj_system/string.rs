use typedown_incremental::QueryDependencyId;
use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::{get_number_typ, get_string_typ};
use crate::db::types::Project;
use crate::db::types::{FuncSignature, LazyTyp};

#[query_derived(TypedownDatabase)]
pub struct TdStringTyp<'db> {}

impl<'db> TdRuntimeObj<'db> for TdStringTyp<'db> {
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
    "@builtin::string".to_string()
  }
}

impl<'db> TdStaticTyp<'db> for TdStringTyp<'db> {
  #[inline]
  fn display_name(&self, _db: &'db TypedownDatabase) -> String {
    "string".to_string()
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
    arg.as_td_string_obj()?;
    Some(arg)
  }

  #[inline]
  fn index_typ(
    &self,
    db: &'db TypedownDatabase,
    _key_typ: &TdTypEnum<'db>,
  ) -> Option<FuncSignature<'db>> {
    let key_typ: TdTypEnum = get_number_typ(db).into();
    Some(FuncSignature::new(
      db,
      None,
      vec![LazyTyp::eager(key_typ)],
      LazyTyp::eager((*self).into()),
    ))
  }
}

impl<'db> TdStringTyp<'db> {
  #[inline]
  pub fn get(db: &'db TypedownDatabase) -> TdStringTyp<'db> {
    get_string_typ(db)
  }
}

#[query_derived(TypedownDatabase)]
pub struct TdStringObj<'db> {
  pub value: IStr,
}

impl<'db> TdRuntimeObj<'db> for TdStringObj<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdStringTyp::get(db).into()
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
    self.value(db).value.as_str().to_string()
  }

  #[inline]
  fn index(&self, db: &'db TypedownDatabase, key: &TdObjEnum<'db>) -> Option<TdObjEnum<'db>> {
    let number = key.as_td_number_obj()?;
    let index = number.value(db).value as usize;
    let char = self.value(db).value.as_str().chars().nth(index)?;
    Some(TdStringObj::new(db, IStr::new(char.encode_utf8(&mut [0u8; 4]))).into())
  }

  #[inline]
  fn len(&self, db: &'db TypedownDatabase) -> Option<usize> {
    Some(self.value(db).value.as_str().chars().count())
  }

  #[inline]
  fn eq(&self, db: &'db TypedownDatabase, other: &TdObjEnum<'db>) -> bool {
    if let TdObjEnum::TdStringObj(other) = other {
      self.value(db).value == other.value(db).value
    } else {
      self.as_id() == other.as_id()
    }
  }

  #[inline]
  fn lt(&self, db: &'db TypedownDatabase, other: &TdObjEnum<'db>) -> bool {
    if let TdObjEnum::TdStringObj(other) = other {
      self.value(db).value.as_str() < other.value(db).value.as_str()
    } else {
      self.as_id() < other.as_id()
    }
  }

  #[inline]
  fn gt(&self, db: &'db TypedownDatabase, other: &TdObjEnum<'db>) -> bool {
    if let TdObjEnum::TdStringObj(other) = other {
      self.value(db).value > other.value(db).value
    } else {
      self.as_id() > other.as_id()
    }
  }

  #[inline]
  fn le(&self, db: &'db TypedownDatabase, other: &TdObjEnum<'db>) -> bool {
    if let TdObjEnum::TdStringObj(other) = other {
      self.value(db).value <= other.value(db).value
    } else {
      self.as_id() <= other.as_id()
    }
  }

  #[inline]
  fn ge(&self, db: &'db TypedownDatabase, other: &TdObjEnum<'db>) -> bool {
    if let TdObjEnum::TdStringObj(other) = other {
      self.value(db).value >= other.value(db).value
    } else {
      self.as_id() >= other.as_id()
    }
  }
}
