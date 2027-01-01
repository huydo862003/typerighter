use std::collections::BTreeMap;
use typedown_incremental::query_interned;
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::bound_variable::TdBoundVariableTyp;
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::types::{CallTypResult, FuncSignature, LazyTyp, ProjectRedNode};

// Free variable instantiated from a bound variable at a specific site
#[query_interned(TypedownDatabase)]
pub struct TdFreeVariableTyp<'db> {
  pub bound_origin: TdBoundVariableTyp<'db>,
  pub instantiation_site: ProjectRedNode,
}

impl<'db> TdFreeVariableTyp<'db> {
  #[inline]
  fn resolve_bound(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    let bound = self.value(db).bound_origin;
    bound.value(db).upper_bound.clone().resolve(db)
  }
}

impl<'db> TdStaticTyp<'db> for TdFreeVariableTyp<'db> {
  #[inline]
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    let bound = self.value(db).bound_origin;
    let name = format!("T{}", bound.value(db).offset);
    match self.resolve_bound(db) {
      Some(bound) if bound.as_td_obj_typ().is_none() => {
        format!("{} <: {}", name, bound.display_name(db))
      }
      _ => name,
    }
  }

  #[inline]
  fn static_vtable(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, TdTypEnum<'db>> {
    self
      .resolve_bound(db)
      .map(|upper| upper.static_vtable(db))
      .unwrap_or_default()
  }

  #[inline]
  fn get_fields(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, LazyTyp<'db>> {
    self
      .resolve_bound(db)
      .map(|upper| upper.get_fields(db))
      .unwrap_or_default()
  }

  #[inline]
  fn lookup_field_typ(&self, db: &'db TypedownDatabase, name: IStr) -> Option<TdTypEnum<'db>> {
    self.resolve_bound(db)?.lookup_field_typ(db, name)
  }

  #[inline]
  fn index_typ(
    &self,
    db: &'db TypedownDatabase,
    key_typ: &TdTypEnum<'db>,
  ) -> Option<FuncSignature<'db>> {
    self.resolve_bound(db)?.index_typ(db, key_typ)
  }

  #[inline]
  fn call_typ(
    &self,
    db: &'db TypedownDatabase,
    arg_typs: Vec<TdTypEnum<'db>>,
  ) -> CallTypResult<'db> {
    match self.resolve_bound(db) {
      Some(resolved) => resolved.call_typ(db, arg_typs),
      None => CallTypResult {
        signature: None,
        diagnostics: vec![],
      },
    }
  }
}

impl<'db> TdRuntimeObj<'db> for TdFreeVariableTyp<'db> {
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
