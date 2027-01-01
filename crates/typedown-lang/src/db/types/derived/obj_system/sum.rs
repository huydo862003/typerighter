use typedown_incremental::query_derived;
use typedown_types::HashSet;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::get_sum_typ;
use crate::db::types::{CallTypResult, FuncSignature, LazyTyp};
use typedown_types::istr::IStr;

// A union type: accepts any of its member types
#[query_derived(TypedownDatabase)]
pub struct TdSumTyp<'db> {
  pub members: HashSet<LazyTyp<'db>>,
}

impl<'db> TdStaticTyp<'db> for TdSumTyp<'db> {
  #[inline]
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    let mut parts: Vec<String> = self
      .value(db)
      .members
      .iter()
      .filter_map(|member| member.resolve(db).map(|typ| typ.display_name(db)))
      .collect();
    parts.sort();
    parts.join(" | ")
  }

  #[inline]
  fn lookup_field_typ(&self, db: &'db TypedownDatabase, name: IStr) -> Option<TdTypEnum<'db>> {
    let mut field_types = vec![];
    for member in self.value(db).members.clone() {
      let resolved = member.resolve(db)?;
      let field_type = resolved.lookup_field_typ(db, name.clone())?;
      field_types.push(LazyTyp::eager(field_type));
    }
    if field_types.is_empty() {
      return None;
    }
    Some(get_sum_typ(db, field_types).into())
  }

  #[inline]
  fn index_typ(
    &self,
    db: &'db TypedownDatabase,
    key_typ: &TdTypEnum<'db>,
  ) -> Option<FuncSignature<'db>> {
    let mut ret_typs = vec![];
    for member in self.value(db).members.clone() {
      let resolved = member.resolve(db)?;
      let signature = resolved.index_typ(db, key_typ)?;
      ret_typs.push(signature.value(db).ret.clone());
    }
    if ret_typs.is_empty() {
      return None;
    }
    let union_ret = get_sum_typ(db, ret_typs).into();
    Some(FuncSignature::new(
      db,
      None,
      vec![LazyTyp::eager(key_typ.clone())],
      LazyTyp::eager(union_ret),
    ))
  }

  #[inline]
  fn call_typ(
    &self,
    db: &'db TypedownDatabase,
    arg_typs: Vec<TdTypEnum<'db>>,
  ) -> CallTypResult<'db> {
    let mut ret_typs = vec![];
    let mut diagnostics = vec![];
    for member in self.value(db).members.clone() {
      let Some(resolved) = member.resolve(db) else {
        return CallTypResult {
          signature: None,
          diagnostics,
        };
      };
      let member_result = resolved.call_typ(db, arg_typs.clone());
      diagnostics.extend(member_result.diagnostics);
      let Some(signature) = member_result.signature else {
        return CallTypResult {
          signature: None,
          diagnostics,
        };
      };
      ret_typs.push(signature.value(db).ret.clone());
    }
    if ret_typs.is_empty() {
      return CallTypResult {
        signature: None,
        diagnostics,
      };
    }
    let union_ret = get_sum_typ(db, ret_typs).into();
    CallTypResult {
      signature: Some(FuncSignature::new(
        db,
        None,
        arg_typs.into_iter().map(LazyTyp::eager).collect(),
        LazyTyp::eager(union_ret),
      )),
      diagnostics,
    }
  }
}

impl<'db> TdRuntimeObj<'db> for TdSumTyp<'db> {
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
  use crate::db::derived::get_builtin_typs::{get_number_typ, get_string_typ};
  use crate::db::types::derived::obj_system::TdProductTyp;
  use crate::db::{QueryStorage, TypedownDatabase};
  use std::collections::BTreeMap;
  use typedown_types::istr::IStr;

  fn make_db() -> TypedownDatabase {
    TypedownDatabase {
      storage: QueryStorage::default(),
    }
  }

  /* field lookup on sum types */

  // when all members share a field, lookup returns the union of their field types
  #[test]
  fn sum_typ_should_union_field_types_when_field_present_on_all_members() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).into();
    let number_typ: TdTypEnum = get_number_typ(&db).into();

    let mut fields1 = BTreeMap::new();
    fields1.insert(IStr::new("val"), LazyTyp::eager(string_typ.clone()));
    let struct1: TdTypEnum = TdProductTyp::new(&db, None, fields1).into();

    let mut fields2 = BTreeMap::new();
    fields2.insert(IStr::new("val"), LazyTyp::eager(number_typ.clone()));
    let struct2: TdTypEnum = TdProductTyp::new(&db, None, fields2).into();

    let sum_typ = get_sum_typ(&db, vec![LazyTyp::eager(struct1), LazyTyp::eager(struct2)]);

    let value_typ = sum_typ.lookup_field_typ(&db, IStr::new("val")).unwrap();
    let expected_members: HashSet<LazyTyp> =
      [LazyTyp::eager(string_typ), LazyTyp::eager(number_typ)]
        .into_iter()
        .collect();
    let actual_members = value_typ
      .as_td_sum_typ()
      .unwrap()
      .value(&db)
      .members
      .clone();
    assert_eq!(actual_members, expected_members);
  }

  // if any member is missing the field, lookup returns None
  #[test]
  fn sum_typ_should_return_none_when_field_missing_on_any_member() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).into();
    let number_typ: TdTypEnum = get_number_typ(&db).into();

    let mut fields1 = BTreeMap::new();
    fields1.insert(IStr::new("val"), LazyTyp::eager(string_typ));
    let struct1: TdTypEnum = TdProductTyp::new(&db, None, fields1).into();

    let mut fields2 = BTreeMap::new();
    fields2.insert(IStr::new("other"), LazyTyp::eager(number_typ));
    let struct2: TdTypEnum = TdProductTyp::new(&db, None, fields2).into();

    let sum_typ = get_sum_typ(&db, vec![LazyTyp::eager(struct1), LazyTyp::eager(struct2)]);

    assert_eq!(sum_typ.lookup_field_typ(&db, IStr::new("val")), None);
  }
}
