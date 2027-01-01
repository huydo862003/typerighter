use std::collections::BTreeMap;
use typedown_incremental::{query_derived, query_interned};
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::types::{CallTypResult, FuncSignature, LazyTyp, TypParams};

/// Existential type: `exists <T0 <: Bound, ...>. Body`
#[query_derived(TypedownDatabase)]
pub struct TdExistentialTyp<'db> {
  #[id]
  pub typ_params: TypParams<'db>,
  #[id]
  pub body: Option<LazyTyp<'db>>,
}

impl<'db> TdStaticTyp<'db> for TdExistentialTyp<'db> {
  #[inline]
  fn typ_params(&self, db: &'db TypedownDatabase) -> Option<TypParams<'db>> {
    Some(self.value(db).typ_params)
  }

  #[inline]
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    let params = self.value(db).typ_params;
    let params_string = params
      .value(db)
      .params
      .iter()
      .enumerate()
      .map(|(index, param)| {
        if let Some(bound) = param.value(db).upper_bound.resolve(db) {
          format!("T{} <: {}", index, bound.display_name(db))
        } else {
          format!("T{}", index)
        }
      })
      .collect::<Vec<_>>()
      .join(", ");

    let body_string = self
      .value(db)
      .body
      .clone()
      .and_then(|body| body.resolve(db))
      .map(|body| body.display_name(db))
      .unwrap_or_else(|| "Never".to_string());

    if params_string.is_empty() {
      format!("exists. {}", body_string)
    } else {
      format!("exists <{}>. {}", params_string, body_string)
    }
  }

  #[inline]
  fn static_vtable(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, TdTypEnum<'db>> {
    self
      .value(db)
      .body
      .clone()
      .and_then(|body| body.resolve(db))
      .map(|body| body.static_vtable(db))
      .unwrap_or_default()
  }

  #[inline]
  fn get_fields(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, LazyTyp<'db>> {
    self
      .value(db)
      .body
      .clone()
      .and_then(|body| body.resolve(db))
      .map(|body| body.get_fields(db))
      .unwrap_or_default()
  }

  #[inline]
  fn lookup_field_typ(&self, db: &'db TypedownDatabase, name: IStr) -> Option<TdTypEnum<'db>> {
    self
      .value(db)
      .body
      .clone()
      .and_then(|body| body.resolve(db))?
      .lookup_field_typ(db, name)
  }

  #[inline]
  fn index_typ(
    &self,
    db: &'db TypedownDatabase,
    key_typ: &TdTypEnum<'db>,
  ) -> Option<FuncSignature<'db>> {
    self
      .value(db)
      .body
      .clone()
      .and_then(|body| body.resolve(db))?
      .index_typ(db, key_typ)
  }

  #[inline]
  fn call_typ(
    &self,
    db: &'db TypedownDatabase,
    arg_typs: Vec<TdTypEnum<'db>>,
  ) -> CallTypResult<'db> {
    let Some(resolved) = self
      .value(db)
      .body
      .clone()
      .and_then(|body| body.resolve(db))
    else {
      return CallTypResult {
        signature: None,
        diagnostics: vec![],
      };
    };
    resolved.call_typ(db, arg_typs)
  }
}

impl<'db> TdRuntimeObj<'db> for TdExistentialTyp<'db> {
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

// Witness variable created when opening an existential during subtype checking
#[query_interned(TypedownDatabase)]
pub struct TdExistentialVariableTyp<'db> {
  pub existential: TdExistentialTyp<'db>,
  pub index: usize,
  pub upper_bound: LazyTyp<'db>,
}

impl<'db> TdExistentialVariableTyp<'db> {
  #[inline]
  fn resolve_bound(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    self.value(db).upper_bound.resolve(db)
  }
}

impl<'db> TdStaticTyp<'db> for TdExistentialVariableTyp<'db> {
  #[inline]
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    let name = format!("T{}", self.value(db).index);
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

impl<'db> TdRuntimeObj<'db> for TdExistentialVariableTyp<'db> {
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
  use crate::db::derived::get_builtin_typs::{
    get_func_typ, get_list_typ, get_number_typ, get_string_typ,
  };
  use crate::db::types::derived::obj_system::TdProductTyp;
  use crate::db::{QueryStorage, TypedownDatabase};

  fn make_db() -> TypedownDatabase {
    TypedownDatabase {
      storage: QueryStorage::default(),
    }
  }

  /* delegation to body */

  // existential typ forwards field lookups and get_fields to its body
  #[test]
  fn existential_typ_should_delegate_field_lookup_to_body() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).into();

    let mut fields = BTreeMap::new();
    fields.insert(IStr::constant_title(), LazyTyp::eager(string_typ.clone()));
    let body_struct: TdTypEnum = TdProductTyp::new(&db, None, fields).into();

    let existential_params = TypParams::new(&db, vec![], vec![]);
    let existential_typ =
      TdExistentialTyp::new(&db, existential_params, Some(LazyTyp::eager(body_struct)));

    assert_eq!(
      existential_typ.lookup_field_typ(&db, IStr::constant_title()),
      Some(string_typ.clone())
    );
    assert_eq!(
      existential_typ.lookup_field_typ(&db, IStr::new("nonexistent")),
      None
    );

    let fields_map = existential_typ.get_fields(&db);
    assert!(fields_map.contains_key(&IStr::constant_title()));
  }

  // existential typ forwards index_typ to its body
  #[test]
  fn existential_typ_should_delegate_index_typ_to_body() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).into();
    let number_typ: TdTypEnum = get_number_typ(&db).into();

    let list_string = get_list_typ(&db)
      .instantiate(&db, vec![LazyTyp::eager(string_typ.clone())])
      .value(&db)
      .typ
      .clone();

    let existential_params = TypParams::new(&db, vec![], vec![]);
    let existential_typ =
      TdExistentialTyp::new(&db, existential_params, Some(LazyTyp::eager(list_string)));

    let index_signature = existential_typ.index_typ(&db, &number_typ).unwrap();
    assert_eq!(
      index_signature.value(&db).ret.clone().resolve(&db).unwrap(),
      string_typ
    );
  }

  // existential typ forwards call_typ to its body and returns the body's return type
  #[test]
  fn existential_typ_should_delegate_call_typ_to_body() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).into();
    let number_typ: TdTypEnum = get_number_typ(&db).into();

    let signature = FuncSignature::new(
      &db,
      None,
      vec![LazyTyp::eager(string_typ.clone())],
      LazyTyp::eager(number_typ.clone()),
    );
    let func_typ: TdTypEnum = get_func_typ(&db, signature).into();

    let existential_params = TypParams::new(&db, vec![], vec![]);
    let existential_typ =
      TdExistentialTyp::new(&db, existential_params, Some(LazyTyp::eager(func_typ)));

    let call_result = existential_typ.call_typ(&db, vec![string_typ]);
    assert!(call_result.diagnostics.is_empty());
    assert_eq!(
      call_result
        .signature
        .unwrap()
        .value(&db)
        .ret
        .clone()
        .resolve(&db)
        .unwrap(),
      number_typ
    );
  }
}
