use typedown_incremental::query_derived;
use typedown_types::HashMap;
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::native_func::FuncKind;
use super::typecheck::{infer_bindings, is_subtyp_of, substitute_bound_variables};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::get_builtin_typs::get_func_typ;
use crate::db::types::{
  CallTypResult, FuncSignature, LazyTyp, Project, ProjectRedNode, RuntimeScope,
};
use crate::syntax::ast::{AstNode, ClosureExpr, IdentLit};
use crate::syntax::diagnostic::{TdDiagnostic, TdDiagnosticKind};
use typedown_types::either::Either;

#[query_derived(TypedownDatabase)]
pub struct TdFuncTyp<'db> {
  #[id]
  pub signature: FuncSignature<'db>,
}

impl<'db> TdRuntimeObj<'db> for TdFuncTyp<'db> {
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
    let signature = self.value(db).signature;
    let params: Vec<String> = signature
      .value(db)
      .params
      .iter()
      .filter_map(|param| param.resolve(db))
      .map(|param| param.source_path(db))
      .collect();
    let ret = signature
      .value(db)
      .ret
      .resolve(db)
      .map(|typ| typ.source_path(db))
      .unwrap_or_default();
    format!("@builtin::function[({}) -> {}]", params.join(", "), ret)
  }
}

impl<'db> TdStaticTyp<'db> for TdFuncTyp<'db> {
  #[inline]
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    let signature = self.value(db).signature;
    let params: Vec<String> = signature
      .value(db)
      .params
      .iter()
      .filter_map(|param| param.resolve(db))
      .map(|param| param.display_name(db))
      .collect();
    let ret = signature
      .value(db)
      .ret
      .resolve(db)
      .map(|typ| typ.display_name(db))
      .unwrap_or_default();
    format!("fn({}) -> {}", params.join(", "), ret)
  }

  #[inline]
  fn runtime_typ(&self, _db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    Some((*self).into())
  }

  #[inline]
  fn call_typ(
    &self,
    db: &'db TypedownDatabase,
    arg_typs: Vec<TdTypEnum<'db>>,
  ) -> CallTypResult<'db> {
    let signature = self.value(db).signature;
    let Some(typ_params) = signature.value(db).typ_params else {
      return CallTypResult {
        signature: Some(signature),
        diagnostics: vec![],
      };
    };

    let params: Vec<TdTypEnum<'db>> = signature
      .value(db)
      .params
      .iter()
      .filter_map(|param| param.resolve(db))
      .collect();
    let bound_variables = &typ_params.value(db).params;
    let target_binder = (bound_variables[0]).value(db).binder.clone();

    // Iterative inference: infer, substitute known bindings, re-infer to propagate
    let mut bindings = infer_bindings(db, &params, &arg_typs);
    for _ in 0..bound_variables.len() {
      // Extract only bindings matching the target binder for substitution
      let partial: HashMap<usize, LazyTyp<'db>> = bindings
        .iter()
        .filter(|((binder, _), _)| binder == &target_binder)
        .map(|((_, offset), typ)| (*offset, LazyTyp::eager(typ.clone())))
        .collect();
      let substituted_params: Vec<TdTypEnum<'db>> = params
        .iter()
        .map(|param| substitute_bound_variables(db, param, &target_binder, &partial))
        .collect();
      let new_bindings = infer_bindings(db, &substituted_params, &arg_typs);
      let mut changed = false;
      for (key, typ) in &new_bindings {
        if !bindings.contains_key(key) {
          bindings.insert(key.clone(), typ.clone());
          changed = true;
        }
      }
      if !changed {
        break;
      }
    }

    // Check bound violations (only for variables from the target binder)
    let mut diagnostics = vec![];
    let resolved: HashMap<usize, LazyTyp<'db>> = bindings
      .iter()
      .filter(|((binder, _), _)| binder == &target_binder)
      .map(|((_, offset), inferred)| {
        if let Some(bound_variable) = bound_variables.get(*offset) {
          let upper_bound = (*bound_variable).value(db).upper_bound.clone();
          if let Some(bound) = upper_bound.resolve(db)
            && !is_subtyp_of(db, inferred, &bound)
          {
            diagnostics.push(TdDiagnosticKind::TypArgBoundViolation {
              name: format!("T{}", offset),
              expected_bound: bound.display_name(db),
              got: inferred.display_name(db),
            });
            return (*offset, upper_bound);
          }
        }
        (*offset, LazyTyp::eager(inferred.clone()))
      })
      .collect();

    // Substitute in params and return type
    let new_params: Vec<TdTypEnum<'db>> = params
      .iter()
      .map(|param| substitute_bound_variables(db, param, &target_binder, &resolved))
      .collect();
    let ret_typ = signature
      .value(db)
      .ret
      .resolve(db)
      .unwrap_or_else(|| get_func_typ(db, signature).into());
    let new_ret = substitute_bound_variables(db, &ret_typ, &target_binder, &resolved);

    CallTypResult {
      signature: Some(FuncSignature::new(
        db,
        None,
        new_params.into_iter().map(LazyTyp::eager).collect(),
        LazyTyp::eager(new_ret),
      )),
      diagnostics,
    }
  }
}

impl<'db> TdFuncTyp<'db> {
  #[inline]
  pub fn get(
    db: &'db TypedownDatabase,
    params: Vec<TdTypEnum<'db>>,
    ret: TdTypEnum<'db>,
  ) -> TdFuncTyp<'db> {
    get_func_typ(
      db,
      FuncSignature::new(
        db,
        None,
        params.into_iter().map(LazyTyp::eager).collect(),
        LazyTyp::eager(ret),
      ),
    )
  }
}

#[query_derived(TypedownDatabase)]
pub struct TdFuncObj<'db> {
  #[id]
  pub name: IStr,
  #[id]
  pub signature: FuncSignature<'db>,
  pub func: FuncKind<'db>,
}

impl<'db> TdRuntimeObj<'db> for TdFuncObj<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    get_func_typ(db, self.value(db).signature).into()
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
  fn call(
    &self,
    db: &'db TypedownDatabase,
    project: Project,
    this: Option<TdObjEnum<'db>>,
    args: Vec<TdObjEnum<'db>>,
  ) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
    match self.value(db).func.clone() {
      FuncKind::Native(kind) => (kind.resolve())(db, project, this, args),
      FuncKind::UserDefined(closure_project_node, defining_scope) => {
        let Some(closure) = ClosureExpr::cast(closure_project_node.node.clone()) else {
          return Err(vec![]);
        };
        let param_idents: Vec<IdentLit> = match closure.params() {
          Some(Either::Left(param_list)) => param_list.params().collect(),
          Some(Either::Right(ident)) => vec![ident],
          None => vec![],
        };
        let params: Vec<IStr> = param_idents
          .into_iter()
          .filter_map(|id| id.value())
          .collect();
        let bindings: Vec<(IStr, TdObjEnum)> = params.into_iter().zip(args).collect();
        // Chain the defining scope as parent so nested closures can resolve outer params
        let runtime_scope = RuntimeScope::new(
          db,
          defining_scope.value(db).scope,
          bindings,
          Some(Box::new(defining_scope)),
        );
        let Some(body_expr) = closure.body() else {
          return Err(vec![]);
        };
        let body_project_node = ProjectRedNode::new(
          closure_project_node.project,
          closure_project_node.file,
          body_expr.syntax().clone(),
        );
        let result = evaluate_node(db, body_project_node, runtime_scope);
        if let Some(value) = result.value(db).value.clone() {
          Ok(value)
        } else {
          Err(result.value(db).diagnostics.clone())
        }
      }
    }
  }
}
