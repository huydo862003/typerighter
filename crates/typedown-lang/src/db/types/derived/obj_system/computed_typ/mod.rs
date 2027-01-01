mod projection;
mod unwrap;

use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use std::hash::Hash;
use strum::FromRepr;
use typedown_incremental::query_derived;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::func::TdFuncObj;
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::types::{FuncSignature, LazyTyp};

use projection::resolve_projection;
use unwrap::resolve_unwrap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr)]
#[repr(u8)]
pub enum TypFn {
  // Projection<T, K>: field type of key K on type T
  Projection = 0,
  // Unwrap<T>: strip nullable and list wrappers to get the underlying schema
  Unwrap = 1,
}

/// Type-level computation that resolves lazily
/// try_resolve returns Some when all args are concrete, None if variables remain
#[query_derived(TypedownDatabase)]
pub struct TdComputedTyp<'db> {
  pub func: TypFn,
  pub args: Vec<TdTypEnum<'db>>,
}

#[query_derived(TypedownDatabase)]
impl<'db> TdComputedTyp<'db> {
  #[query_derived]
  pub fn try_resolve(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    match self.value(db).func {
      TypFn::Projection => {
        let args = self.value(db).args.clone();
        resolve_projection(db, args.first()?, args.get(1)?)
      }
      TypFn::Unwrap => {
        let args = self.value(db).args.clone();
        resolve_unwrap(db, args.first()?)
      }
    }
  }

  pub fn simplify(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    self.try_resolve(db).unwrap_or_else(|| (*self).into())
  }
}

impl<'db> TdRuntimeObj<'db> for TdComputedTyp<'db> {
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdTypTyp::get(db).into()
  }
  fn get_owned_field(&self, _db: &'db TypedownDatabase, _key: IStr) -> Option<TdObjEnum<'db>> {
    None
  }
  fn get_builtin_field(&self, _db: &'db TypedownDatabase, _key: IStr) -> Option<TdObjEnum<'db>> {
    None
  }
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    self.display_name(db)
  }
}

impl<'db> TdStaticTyp<'db> for TdComputedTyp<'db> {
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    match self.try_resolve(db) {
      Some(resolved) => resolved.display_name(db),
      None => {
        let func_name = match self.value(db).func {
          TypFn::Projection => "Projection",
          TypFn::Unwrap => "Unwrap",
        };
        let args: Vec<String> = self
          .value(db)
          .args
          .iter()
          .map(|arg| arg.display_name(db))
          .collect();
        format!("{}<{}>", func_name, args.join(", "))
      }
    }
  }

  fn lookup_field_typ(&self, db: &'db TypedownDatabase, name: IStr) -> Option<TdTypEnum<'db>> {
    self.try_resolve(db)?.lookup_field_typ(db, name)
  }

  fn get_fields(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, LazyTyp<'db>> {
    self
      .try_resolve(db)
      .map(|typ| typ.get_fields(db))
      .unwrap_or_default()
  }

  fn runtime_vtable(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, TdFuncObj<'db>> {
    self
      .try_resolve(db)
      .map(|typ| typ.runtime_vtable(db))
      .unwrap_or_default()
  }

  fn static_vtable(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, TdTypEnum<'db>> {
    self
      .try_resolve(db)
      .map(|typ| typ.static_vtable(db))
      .unwrap_or_default()
  }

  fn index_typ(
    &self,
    db: &'db TypedownDatabase,
    key_typ: &TdTypEnum<'db>,
  ) -> Option<FuncSignature<'db>> {
    self.try_resolve(db)?.index_typ(db, key_typ)
  }

  fn runtime_typ(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    self.try_resolve(db)
  }
}
