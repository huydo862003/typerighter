use std::collections::BTreeMap;
use typedown_incremental::query_derived;
use typedown_types::either::Either;
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::typecheck::validate_typ_params;
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::get_builtin_typs::{get_dict_typ, get_obj_typ, get_string_typ};
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::types::{
  Binder, BuiltinSchemaKind, FuncSignature, InstantiateResult, LazyTyp, TdBoundVariableTyp,
  TypParams, Variance,
};
use crate::db::types::{Project, ProjectRedNode};
use crate::syntax::diagnostic::*;

#[query_derived(TypedownDatabase)]
pub struct TdDictTyp<'db> {
  pub key_typ: Option<LazyTyp<'db>>,
  pub value_typ: Option<LazyTyp<'db>>,
}

impl<'db> TdRuntimeObj<'db> for TdDictTyp<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdTypTyp::get(db).into()
  }

  #[inline]
  fn get_owned_field(&self, _db: &'db TypedownDatabase, _key: &str) -> Option<TdObjEnum<'db>> {
    None
  }

  #[inline]
  fn get_builtin_field(&self, _db: &'db TypedownDatabase, _key: &str) -> Option<TdObjEnum<'db>> {
    None
  }

  #[inline]
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    match (
      self
        .value(db)
        .key_typ
        .as_ref()
        .and_then(|lazy_typ| lazy_typ.resolve(db)),
      self
        .value(db)
        .value_typ
        .as_ref()
        .and_then(|lazy_typ| lazy_typ.resolve(db)),
    ) {
      (Some(key_typ), Some(value_typ)) => format!(
        "@builtin::dict[{}, {}]",
        key_typ.source_path(db),
        value_typ.source_path(db)
      ),
      _ => "@builtin::dict".to_string(),
    }
  }
}

impl<'db> TdStaticTyp<'db> for TdDictTyp<'db> {
  #[inline]
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    match (
      self
        .value(db)
        .key_typ
        .as_ref()
        .and_then(|lazy_typ| lazy_typ.resolve(db)),
      self
        .value(db)
        .value_typ
        .as_ref()
        .and_then(|lazy_typ| lazy_typ.resolve(db)),
    ) {
      (Some(key_typ), Some(value_typ)) => {
        format!(
          "dict[{}, {}]",
          key_typ.display_name(db),
          value_typ.display_name(db)
        )
      }
      _ => "dict".to_string(),
    }
  }

  #[inline]
  fn runtime_typ(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    if self.value(db).key_typ.is_none() || self.value(db).value_typ.is_none() {
      return None;
    }
    Some((*self).into())
  }

  #[inline]
  fn construct(
    &self,
    db: &'db TypedownDatabase,
    _project: Project,
    args: Vec<TdObjEnum<'db>>,
  ) -> Option<TdObjEnum<'db>> {
    let mut entries = BTreeMap::new();
    for arg in args {
      let pair = *arg.as_td_list_obj()?;
      if pair.len(db) != 2 {
        return None;
      }
      let key_obj = pair.get(db, 0)?;
      let key_string = key_obj.as_td_string_obj()?.value(db).value.clone();
      let value = pair.get(db, 1)?;
      entries.insert(IStr::new(&key_string), Either::Right(value));
    }
    Some(TdDictObj::new(db, entries).into())
  }

  #[inline]
  fn arity(&self, db: &'db TypedownDatabase) -> usize {
    if self.value(db).key_typ.is_some() && self.value(db).value_typ.is_some() {
      0
    } else {
      2
    }
  }

  #[inline]
  fn get_typ_args(&self, db: &'db TypedownDatabase) -> Vec<TdTypEnum<'db>> {
    match (
      self
        .value(db)
        .key_typ
        .as_ref()
        .and_then(|lazy_typ| lazy_typ.resolve(db)),
      self
        .value(db)
        .value_typ
        .as_ref()
        .and_then(|lazy_typ| lazy_typ.resolve(db)),
    ) {
      (Some(key_typ), Some(value_typ)) => vec![key_typ, value_typ],
      _ => vec![],
    }
  }

  #[inline]
  fn to_typ_enum(&self, _db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    (*self).into()
  }

  #[inline]
  fn instantiate(
    &self,
    db: &'db TypedownDatabase,
    args: Vec<LazyTyp<'db>>,
  ) -> InstantiateResult<'db> {
    let self_typ: TdTypEnum = (*self).into();
    let params = self.typ_params(db);
    let diagnostics = validate_typ_params(db, params.as_ref(), &args);
    if diagnostics.iter().any(|diagnostic| {
      matches!(
        diagnostic,
        TdDiagnostic {
          kind: TdDiagnosticKind::WrongTypArgCount { .. },
          ..
        }
      )
    }) {
      return InstantiateResult::new(db, self_typ, diagnostics);
    }
    if args.len() == 2 {
      InstantiateResult::new(
        db,
        TdDictTyp::new(db, Some(args[0].clone()), Some(args[1].clone())).into(),
        diagnostics,
      )
    } else {
      InstantiateResult::new(db, self_typ, diagnostics)
    }
  }

  #[inline]
  fn typ_params(&self, db: &'db TypedownDatabase) -> Option<TypParams<'db>> {
    let obj_typ = LazyTyp::eager(get_obj_typ(db).get().into());
    let mut bindings = Vec::new();
    if let Some(key) = self.value(db).key_typ.clone() {
      bindings.push(key);
    }
    if let Some(value) = self.value(db).value_typ.clone() {
      bindings.push(value);
    }
    Some(TypParams::new(
      db,
      vec![
        TdBoundVariableTyp::new(
          db,
          Binder::BuiltinSchema(BuiltinSchemaKind::Dict),
          0,
          obj_typ.clone(),
          Variance::Covariant,
        ),
        TdBoundVariableTyp::new(
          db,
          Binder::BuiltinSchema(BuiltinSchemaKind::Dict),
          1,
          obj_typ,
          Variance::Covariant,
        ),
      ],
      bindings,
    ))
  }

  #[inline]
  fn index_typ(
    &self,
    db: &'db TypedownDatabase,
    _key_type: &TdTypEnum<'db>,
  ) -> Option<FuncSignature<'db>> {
    let value_typ = self
      .value(db)
      .value_typ
      .as_ref()
      .and_then(|typ| typ.resolve(db))?;
    let key_typ = self
      .value(db)
      .key_typ
      .as_ref()
      .and_then(|typ| typ.resolve(db))
      .unwrap_or_else(|| get_string_typ(db).get().into());
    Some(FuncSignature::new(
      db,
      None,
      vec![LazyTyp::eager(key_typ)],
      LazyTyp::eager(value_typ),
    ))
  }
}

impl<'db> TdDictTyp<'db> {
  #[inline]
  pub fn get(db: &'db TypedownDatabase) -> TdDictTyp<'db> {
    get_dict_typ(db).get()
  }
}

#[query_derived(TypedownDatabase)]
pub struct TdDictObj<'db> {
  pub entries: BTreeMap<IStr, Either<ProjectRedNode, TdObjEnum<'db>>>,
}

// Hash entry count + keys only, skip values to avoid deep recursion

impl<'db> TdRuntimeObj<'db> for TdDictObj<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdDictTyp::get(db).into()
  }

  #[inline]
  fn get_owned_field(&self, db: &'db TypedownDatabase, key: &str) -> Option<TdObjEnum<'db>> {
    match self.value(db).entries.get(key).cloned()? {
      Either::Left(project_node) => {
        let file_scope = get_file_runtime_scope(db, project_node.project, project_node.file).get();
        evaluate_node(db, project_node, file_scope)
          .get()
          .value(db)
          .value
          .clone()
      }
      Either::Right(obj) => Some(obj),
    }
  }

  #[inline]
  fn get_builtin_field(&self, db: &'db TypedownDatabase, key: &str) -> Option<TdObjEnum<'db>> {
    if !key.starts_with('_') {
      return None;
    }
    match self.value(db).entries.get(key).cloned()? {
      Either::Left(project_node) => {
        let file_scope = get_file_runtime_scope(db, project_node.project, project_node.file).get();
        evaluate_node(db, project_node, file_scope)
          .get()
          .value(db)
          .value
          .clone()
      }
      Either::Right(obj) => Some(obj),
    }
  }

  #[inline]
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    self.get_typ(db).source_path(db)
  }

  #[inline]
  fn index(&self, db: &'db TypedownDatabase, key: &TdObjEnum<'db>) -> Option<TdObjEnum<'db>> {
    let string_key = key.as_td_string_obj()?;
    self.get_owned_field(db, &string_key.value(db).value)
  }

  #[inline]
  fn len(&self, db: &'db TypedownDatabase) -> Option<usize> {
    Some(self.value(db).entries.len())
  }
}
