use typedown_incremental::query_derived;
use typedown_types::either::Either;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::typecheck::validate_typ_params;
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::get_builtin_typs::{get_list_typ, get_number_typ, get_obj_typ};
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::types::{
  Binder, BuiltinSchemaKind, FuncSignature, InstantiateResult, LazyTyp, TdBoundVariableTyp,
  TypParams, Variance,
};
use crate::db::types::{Project, ProjectRedNode};
use crate::syntax::diagnostic::*;

#[query_derived(TypedownDatabase)]
pub struct TdListTyp<'db> {
  pub element_typ: Option<LazyTyp<'db>>,
}

impl<'db> TdListTyp<'db> {
  #[inline]
  pub fn element(self, db: &'db TypedownDatabase) -> Option<LazyTyp<'db>> {
    self.value(db).element_typ.clone()
  }
}

impl<'db> TdRuntimeObj<'db> for TdListTyp<'db> {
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
    match self.element(db).and_then(|element| element.resolve(db)) {
      Some(element) => format!("@builtin::list[{}]", element.source_path(db)),
      None => "@builtin::list".to_string(),
    }
  }

  // Type instantiation: list[string] at runtime
  #[inline]
  fn index(&self, db: &'db TypedownDatabase, key: &TdObjEnum<'db>) -> Option<TdObjEnum<'db>> {
    let arg_typ = key.as_td_typ_obj()?.clone();
    let result = self
      .instantiate(db, vec![LazyTyp::eager(arg_typ)])
      .value(db)
      .typ
      .clone();
    Some(TdObjEnum::from(result))
  }
}

impl<'db> TdStaticTyp<'db> for TdListTyp<'db> {
  #[inline]
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    match self.element(db).and_then(|element| element.resolve(db)) {
      Some(element) => format!("list[{}]", element.display_name(db)),
      None => "list".to_string(),
    }
  }

  #[inline]
  fn runtime_typ(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    self.element(db)?;
    Some((*self).into())
  }

  #[inline]
  fn construct(
    &self,
    db: &'db TypedownDatabase,
    _project: Project,
    args: Vec<TdObjEnum<'db>>,
  ) -> Option<TdObjEnum<'db>> {
    let items = args.into_iter().map(Either::Right).collect();
    Some(TdListObj::new(db, items).into())
  }

  #[inline]
  fn arity(&self, db: &'db TypedownDatabase) -> usize {
    if self.element(db).is_some() { 0 } else { 1 }
  }

  #[inline]
  fn get_typ_args(&self, db: &'db TypedownDatabase) -> Vec<TdTypEnum<'db>> {
    match self.element(db).and_then(|element| element.resolve(db)) {
      Some(element) => vec![element],
      None => vec![],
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
    if args.len() == 1 {
      InstantiateResult::new(
        db,
        TdListTyp::new(db, Some(args[0].clone())).into(),
        diagnostics,
      )
    } else {
      InstantiateResult::new(db, self_typ, diagnostics)
    }
  }

  #[inline]
  fn typ_params(&self, db: &'db TypedownDatabase) -> Option<TypParams<'db>> {
    let param = TdBoundVariableTyp::new(
      db,
      Binder::BuiltinSchema(BuiltinSchemaKind::List),
      0,
      LazyTyp::eager(get_obj_typ(db).get().into()),
      Variance::Covariant,
    );
    let bindings = self.element(db).into_iter().collect();
    Some(TypParams::new(db, vec![param], bindings))
  }

  #[inline]
  fn index_typ(
    &self,
    db: &'db TypedownDatabase,
    _key_typ: &TdTypEnum<'db>,
  ) -> Option<FuncSignature<'db>> {
    let element = self.element(db).and_then(|element| element.resolve(db))?;
    let key_typ: TdTypEnum = get_number_typ(db).get().into();
    Some(FuncSignature::new(
      db,
      None,
      vec![LazyTyp::eager(key_typ)],
      LazyTyp::eager(element),
    ))
  }
}

impl<'db> TdListTyp<'db> {
  #[inline]
  pub fn get(db: &'db TypedownDatabase) -> TdListTyp<'db> {
    get_list_typ(db).get()
  }
}

#[query_derived(TypedownDatabase)]
pub struct TdListObj<'db> {
  pub items: Vec<Either<ProjectRedNode, TdObjEnum<'db>>>,
}

// Hash item count only to avoid walking the full list

impl<'db> TdRuntimeObj<'db> for TdListObj<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdListTyp::get(db).into()
  }

  #[inline]
  fn get_owned_field(&self, db: &'db TypedownDatabase, key: &str) -> Option<TdObjEnum<'db>> {
    let index: usize = key.parse().ok()?;
    self.get(db, index)
  }

  #[inline]
  fn get_builtin_field(&self, _db: &'db TypedownDatabase, _key: &str) -> Option<TdObjEnum<'db>> {
    None
  }

  #[inline]
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    self.get_typ(db).source_path(db)
  }

  #[inline]
  fn index(&self, db: &'db TypedownDatabase, key: &TdObjEnum<'db>) -> Option<TdObjEnum<'db>> {
    let number = key.as_td_number_obj()?;
    let index = number.value(db).value as usize;
    self.get(db, index)
  }

  #[inline]
  fn len(&self, db: &'db TypedownDatabase) -> Option<usize> {
    Some(self.value(db).items.len())
  }
}

impl<'db> TdListObj<'db> {
  #[inline]
  pub fn len(self, db: &'db TypedownDatabase) -> usize {
    self.value(db).items.len()
  }

  #[inline]
  pub fn get(self, db: &'db TypedownDatabase, index: usize) -> Option<TdObjEnum<'db>> {
    match self.value(db).items.clone().into_iter().nth(index)? {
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
}
