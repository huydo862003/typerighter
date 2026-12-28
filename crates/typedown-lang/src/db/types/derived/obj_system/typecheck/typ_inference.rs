//! Type inference primitives: binding inference and bound variable substitution

use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use hashbrown::HashMap;

use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::{get_func_typ, get_sum_typ};
use crate::db::types::LazyTyp;

use crate::db::types::FuncSignature;
use crate::db::types::derived::obj_system::bound_variable::{Binder, TdBoundVariableTyp};
use crate::db::types::derived::obj_system::computed_typ::TdComputedTyp;
use crate::db::types::derived::obj_system::dict::TdDictTyp;
use crate::db::types::derived::obj_system::func::{TdFuncObj, TdFuncTyp};
use crate::db::types::derived::obj_system::instance::TdMetatypeInstanceTyp;
use crate::db::types::derived::obj_system::list::TdListTyp;
use crate::db::types::derived::obj_system::product::TdProductTyp;
use crate::db::types::derived::obj_system::schema::TdSchemaTyp;
use crate::db::types::derived::obj_system::{TdStaticTyp, TdTypEnum};

// Substitute bound variables that match the target binder
// Only replaces variables from the specified scope, leaving others untouched
pub(crate) fn substitute_bound_variables<'db>(
  db: &'db TypedownDatabase,
  typ: &TdTypEnum<'db>,
  target_binder: &Binder,
  bindings: &HashMap<usize, LazyTyp<'db>>,
) -> TdTypEnum<'db> {
  match typ {
    TdTypEnum::TdBoundVariableTyp(bound_variable) => {
      let binder = (*bound_variable).value(db).binder.clone();
      if &binder != target_binder {
        return typ.clone();
      }
      let offset = (*bound_variable).value(db).offset;
      if let Some(binding) = bindings.get(&offset) {
        binding.resolve(db).unwrap_or_else(|| typ.clone())
      } else {
        (*bound_variable)
          .value(db)
          .upper_bound
          .clone()
          .resolve(db)
          .unwrap_or_else(|| typ.clone())
      }
    }
    TdTypEnum::TdFreeVariableTyp(_) | TdTypEnum::TdExistentialVariableTyp(_) => typ.clone(),
    TdTypEnum::TdFuncTyp(func) => {
      let signature = func.value(db).signature;
      let new_params: Vec<LazyTyp<'db>> = signature
        .value(db)
        .params
        .iter()
        .filter_map(|param| {
          let resolved = param.resolve(db)?;
          Some(LazyTyp::eager(substitute_bound_variables(
            db,
            &resolved,
            target_binder,
            bindings,
          )))
        })
        .collect();
      let new_ret = signature
        .value(db)
        .ret
        .resolve(db)
        .map(|resolved| {
          LazyTyp::eager(substitute_bound_variables(
            db,
            &resolved,
            target_binder,
            bindings,
          ))
        })
        .unwrap_or(signature.value(db).ret.clone());
      get_func_typ(
        db,
        FuncSignature::new(db, signature.value(db).typ_params, new_params, new_ret),
      )
      .get()
      .into()
    }
    TdTypEnum::TdListTyp(list) => {
      if let Some(element) = list.element(db)
        && let Some(resolved_element) = element.resolve(db)
      {
        let substituted =
          substitute_bound_variables(db, &resolved_element, target_binder, bindings);
        return TdListTyp::new(db, Some(LazyTyp::eager(substituted))).into();
      }
      typ.clone()
    }
    TdTypEnum::TdDictTyp(dict) => {
      let new_key = dict
        .value(db)
        .key_typ
        .as_ref()
        .and_then(|key| key.resolve(db))
        .map(|key| {
          LazyTyp::eager(substitute_bound_variables(
            db,
            &key,
            target_binder,
            bindings,
          ))
        });
      let new_value = dict
        .value(db)
        .value_typ
        .as_ref()
        .and_then(|value| value.resolve(db))
        .map(|value| {
          LazyTyp::eager(substitute_bound_variables(
            db,
            &value,
            target_binder,
            bindings,
          ))
        });
      if new_key.is_some() || new_value.is_some() {
        return TdDictTyp::new(db, new_key, new_value).into();
      }
      typ.clone()
    }
    TdTypEnum::TdSumTyp(sum) => {
      let new_members: Vec<LazyTyp<'db>> = sum
        .value(db)
        .members
        .iter()
        .map(|member| {
          member
            .resolve(db)
            .map(|resolved| {
              LazyTyp::eager(substitute_bound_variables(
                db,
                &resolved,
                target_binder,
                bindings,
              ))
            })
            .unwrap_or_else(|| member.clone())
        })
        .collect();
      get_sum_typ(db, new_members).get().into()
    }
    TdTypEnum::TdProductTyp(product) => {
      let new_fields: BTreeMap<IStr, LazyTyp<'db>> = product
        .value(db)
        .fields
        .clone()
        .into_iter()
        .map(|(name, lazy)| {
          let substituted = lazy
            .resolve(db)
            .map(|resolved| {
              LazyTyp::eager(substitute_bound_variables(
                db,
                &resolved,
                target_binder,
                bindings,
              ))
            })
            .unwrap_or(lazy);
          (name, substituted)
        })
        .collect();
      TdProductTyp::new(db, None, new_fields).into()
    }
    TdTypEnum::TdSchemaTyp(schema) => {
      let vtable = schema.value(db).vtable.clone();
      let has_variables = vtable.values().any(|func| {
        let signature = func.value(db).signature;
        signature.value(db).params.iter().any(|lazy| {
          lazy
            .resolve(db)
            .is_some_and(|typ| contains_variable(db, &typ))
        }) || signature
          .value(db)
          .ret
          .resolve(db)
          .is_some_and(|typ| contains_variable(db, &typ))
      });
      if !has_variables {
        return typ.clone();
      }
      let new_vtable: BTreeMap<IStr, TdFuncObj<'db>> = vtable
        .into_iter()
        .map(|(name, func)| {
          let signature = func.value(db).signature;
          let new_params: Vec<LazyTyp<'db>> = signature
            .value(db)
            .params
            .iter()
            .filter_map(|param| {
              let resolved = param.resolve(db)?;
              Some(LazyTyp::eager(substitute_bound_variables(
                db,
                &resolved,
                target_binder,
                bindings,
              )))
            })
            .collect();
          let new_ret = signature
            .value(db)
            .ret
            .resolve(db)
            .map(|resolved| {
              LazyTyp::eager(substitute_bound_variables(
                db,
                &resolved,
                target_binder,
                bindings,
              ))
            })
            .unwrap_or(signature.value(db).ret.clone());
          let new_signature =
            FuncSignature::new(db, signature.value(db).typ_params, new_params, new_ret);
          let new_func = TdFuncObj::new(
            db,
            name.as_str().to_string(),
            new_signature,
            func.value(db).func.clone(),
          );
          (name, new_func)
        })
        .collect();
      TdSchemaTyp::new(
        db,
        schema.value(db).name.clone(),
        schema.value(db).builtins.clone(),
        schema.value(db).fields.clone(),
        new_vtable,
        schema.value(db).parent.clone(),
        schema.value(db).schema_typ_params,
      )
      .into()
    }
    TdTypEnum::TdComputedTyp(computed) => {
      let new_args: Vec<TdTypEnum<'db>> = computed
        .value(db)
        .args
        .iter()
        .map(|arg| substitute_bound_variables(db, arg, target_binder, bindings))
        .collect();
      let result = TdComputedTyp::new(db, computed.value(db).func, new_args);
      result.simplify(db)
    }
    // Existentials bind their own variables, substituting outer bindings would be incorrect
    TdTypEnum::TdExistentialTyp(_) => typ.clone(),
    TdTypEnum::TdMetatypeInstanceTyp(instance_typ) => {
      let substituted = substitute_bound_variables(
        db,
        &instance_typ.value(db).inner.clone(),
        target_binder,
        bindings,
      );
      let result = TdMetatypeInstanceTyp::new(db, substituted);
      // metatype_instance<lit<X>> -> X (normalize after substitution)
      result.resolve_to_typ(db).unwrap_or_else(|| result.into())
    }
    // Primitives, no internal type structure
    _ => typ.clone(),
  }
}

// Infer type variable bindings by matching parameter types against argument types
// Key is (Binder, offset) to prevent collision between variables from different scopes
pub(crate) fn infer_bindings<'db>(
  db: &'db TypedownDatabase,
  params: &[TdTypEnum<'db>],
  args: &[TdTypEnum<'db>],
) -> HashMap<(Binder, usize), TdTypEnum<'db>> {
  fn infer_from_pair<'db>(
    db: &'db TypedownDatabase,
    param: &TdTypEnum<'db>,
    arg: &TdTypEnum<'db>,
    bindings: &mut HashMap<(Binder, usize), TdTypEnum<'db>>,
  ) {
    match param {
      TdTypEnum::TdBoundVariableTyp(bound_variable) => {
        let binder = (*bound_variable).value(db).binder.clone();
        let offset = (*bound_variable).value(db).offset;
        bindings
          .entry((binder, offset))
          .and_modify(|existing| {
            if *existing != *arg {
              *existing = get_sum_typ(
                db,
                vec![
                  LazyTyp::eager(existing.clone()),
                  LazyTyp::eager(arg.clone()),
                ],
              )
              .get()
              .into();
            }
          })
          .or_insert_with(|| arg.clone());
      }
      TdTypEnum::TdFreeVariableTyp(_) | TdTypEnum::TdExistentialVariableTyp(_) => {}
      TdTypEnum::TdFuncTyp(func_param) => {
        if let TdTypEnum::TdFuncTyp(func_arg) = arg {
          let param_signature = func_param.value(db).signature;
          let arg_signature = func_arg.value(db).signature;
          for (param_lazy, arg_lazy) in param_signature
            .value(db)
            .params
            .iter()
            .zip(arg_signature.value(db).params.iter())
          {
            if let (Some(param), Some(arg)) = (param_lazy.resolve(db), arg_lazy.resolve(db)) {
              infer_from_pair(db, &param, &arg, bindings);
            }
          }
          if let (Some(param_ret), Some(arg_ret)) = (
            param_signature.value(db).ret.resolve(db),
            arg_signature.value(db).ret.resolve(db),
          ) {
            infer_from_pair(db, &param_ret, &arg_ret, bindings);
          }
        }
      }
      TdTypEnum::TdListTyp(list_param) => {
        if let TdTypEnum::TdListTyp(list_arg) = arg {
          for (param, arg) in list_param
            .get_typ_args(db)
            .iter()
            .zip(list_arg.get_typ_args(db).iter())
          {
            infer_from_pair(db, param, arg, bindings);
          }
        }
      }
      TdTypEnum::TdDictTyp(dict_param) => {
        if let TdTypEnum::TdDictTyp(dict_arg) = arg {
          for (param, arg) in dict_param
            .get_typ_args(db)
            .iter()
            .zip(dict_arg.get_typ_args(db).iter())
          {
            infer_from_pair(db, param, arg, bindings);
          }
        }
      }
      _ => {}
    }
  }

  let mut bindings = HashMap::new();
  for (param, arg) in params.iter().zip(args.iter()) {
    infer_from_pair(db, param, arg, &mut bindings);
  }
  bindings
}

/// Substitute type variables (keyed by TdBoundVariableTyp) with their resolved bindings
pub fn substitute_variables<'db>(
  db: &'db TypedownDatabase,
  typ: &TdTypEnum<'db>,
  bindings: &HashMap<TdBoundVariableTyp<'db>, LazyTyp<'db>>,
) -> TdTypEnum<'db> {
  match typ {
    TdTypEnum::TdBoundVariableTyp(bound_variable) => {
      if let Some(binding) = bindings.get(bound_variable) {
        binding.resolve(db).unwrap_or_else(|| typ.clone())
      } else {
        (*bound_variable)
          .value(db)
          .upper_bound
          .clone()
          .resolve(db)
          .unwrap_or_else(|| typ.clone())
      }
    }
    TdTypEnum::TdFreeVariableTyp(_) | TdTypEnum::TdExistentialVariableTyp(_) => typ.clone(),
    TdTypEnum::TdFuncTyp(func) => {
      let signature = func.value(db).signature;
      let new_params: Vec<TdTypEnum<'db>> = signature
        .value(db)
        .params
        .iter()
        .filter_map(|param| {
          let resolved = param.resolve(db)?;
          Some(substitute_variables(db, &resolved, bindings))
        })
        .collect();
      let new_ret = signature
        .value(db)
        .ret
        .resolve(db)
        .map(|resolved| substitute_variables(db, &resolved, bindings))
        .unwrap_or_else(|| typ.clone());
      TdFuncTyp::get(db, new_params, new_ret).into()
    }
    TdTypEnum::TdListTyp(list) => {
      if let Some(element) = list.element(db)
        && let Some(resolved_element) = element.resolve(db)
      {
        let substituted = substitute_variables(db, &resolved_element, bindings);
        return TdListTyp::new(db, Some(LazyTyp::eager(substituted))).into();
      }
      typ.clone()
    }
    TdTypEnum::TdDictTyp(dict) => {
      let new_key = dict
        .value(db)
        .key_typ
        .as_ref()
        .and_then(|key| key.resolve(db))
        .map(|key| LazyTyp::eager(substitute_variables(db, &key, bindings)));
      let new_value = dict
        .value(db)
        .value_typ
        .as_ref()
        .and_then(|value| value.resolve(db))
        .map(|value| LazyTyp::eager(substitute_variables(db, &value, bindings)));
      if new_key.is_some() || new_value.is_some() {
        return TdDictTyp::new(db, new_key, new_value).into();
      }
      typ.clone()
    }
    TdTypEnum::TdSumTyp(sum) => {
      let new_members: Vec<LazyTyp<'db>> = sum
        .value(db)
        .members
        .iter()
        .map(|member| {
          member
            .resolve(db)
            .map(|resolved| LazyTyp::eager(substitute_variables(db, &resolved, bindings)))
            .unwrap_or_else(|| member.clone())
        })
        .collect();
      get_sum_typ(db, new_members).get().into()
    }
    TdTypEnum::TdProductTyp(product) => {
      let new_fields: BTreeMap<IStr, LazyTyp<'db>> = product
        .value(db)
        .fields
        .clone()
        .into_iter()
        .map(|(name, lazy)| {
          let substituted = lazy
            .resolve(db)
            .map(|resolved| LazyTyp::eager(substitute_variables(db, &resolved, bindings)))
            .unwrap_or(lazy);
          (name, substituted)
        })
        .collect();
      TdProductTyp::new(db, None, new_fields).into()
    }
    TdTypEnum::TdMetatypeInstanceTyp(instance_typ) => {
      let substituted = substitute_variables(db, &instance_typ.value(db).inner.clone(), bindings);
      let result = TdMetatypeInstanceTyp::new(db, substituted);
      // metatype_instance<lit<X>> -> X (normalize after substitution)
      result.resolve_to_typ(db).unwrap_or_else(|| result.into())
    }
    TdTypEnum::TdSchemaTyp(schema) => {
      let vtable = schema.value(db).vtable.clone();
      // Check for variables in eager types only (skip lazy to avoid resolving self-references)
      let has_variables = vtable.values().any(|func| {
        let signature = func.value(db).signature;
        signature.value(db).params.iter().any(|lazy| {
          lazy
            .resolve(db)
            .is_some_and(|typ| contains_variable(db, &typ))
        }) || signature
          .value(db)
          .ret
          .resolve(db)
          .is_some_and(|typ| contains_variable(db, &typ))
      });
      if !has_variables {
        return typ.clone();
      }
      let new_vtable: BTreeMap<IStr, TdFuncObj<'db>> = vtable
        .into_iter()
        .map(|(name, func)| {
          let signature = func.value(db).signature;
          let new_params: Vec<LazyTyp<'db>> = signature
            .value(db)
            .params
            .iter()
            .filter_map(|param| {
              let resolved = param.resolve(db)?;
              Some(LazyTyp::eager(substitute_variables(
                db, &resolved, bindings,
              )))
            })
            .collect();
          let new_ret = signature
            .value(db)
            .ret
            .resolve(db)
            .map(|resolved| LazyTyp::eager(substitute_variables(db, &resolved, bindings)))
            .unwrap_or(signature.value(db).ret.clone());
          let new_signature =
            FuncSignature::new(db, signature.value(db).typ_params, new_params, new_ret);
          let new_func = TdFuncObj::new(
            db,
            name.as_str().to_string(),
            new_signature,
            func.value(db).func.clone(),
          );
          (name, new_func)
        })
        .collect();
      let new_name = {
        let base = schema.value(db).name.clone();
        let substituted_display: Vec<String> = bindings
          .values()
          .filter_map(|lazy| lazy.resolve(db))
          .map(|typ| typ.display_name(db))
          .collect();
        if substituted_display.is_empty() {
          base
        } else {
          format!(
            "{}[{}]",
            base
              .trim_end_matches(']')
              .split('[')
              .next()
              .unwrap_or(&base),
            substituted_display.join(", ")
          )
        }
      };
      TdSchemaTyp::new(
        db,
        new_name,
        schema.value(db).builtins.clone(),
        schema.value(db).fields.clone(),
        new_vtable,
        schema.value(db).parent.clone(),
        None,
      )
      .into()
    }
    // Substitute args, then simplify (resolve if all args are now concrete)
    TdTypEnum::TdComputedTyp(computed) => {
      let new_args: Vec<TdTypEnum<'db>> = computed
        .value(db)
        .args
        .iter()
        .map(|arg| substitute_variables(db, arg, bindings))
        .collect();
      let result = TdComputedTyp::new(db, computed.value(db).func, new_args);
      result.simplify(db)
    }
    TdTypEnum::TdExistentialTyp(_) => typ.clone(),
    _ => typ.clone(),
  }
}

/// Check if a type contains any unresolved bound type variables
pub fn contains_variable<'db>(db: &'db TypedownDatabase, typ: &TdTypEnum<'db>) -> bool {
  match typ {
    TdTypEnum::TdBoundVariableTyp(_) => true,
    TdTypEnum::TdMetatypeInstanceTyp(instance_typ) => {
      contains_variable(db, &instance_typ.value(db).inner)
    }
    TdTypEnum::TdSumTyp(sum) => sum
      .value(db)
      .members
      .iter()
      .filter_map(|member| member.as_eager())
      .any(|member| contains_variable(db, &member)),
    TdTypEnum::TdListTyp(list) => list
      .element(db)
      .and_then(|element| element.as_eager())
      .is_some_and(|element| contains_variable(db, &element)),
    TdTypEnum::TdComputedTyp(computed) => computed
      .value(db)
      .args
      .iter()
      .any(|arg| contains_variable(db, arg)),
    _ => false,
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db::QueryStorage;
  use crate::db::derived::get_builtin_typs::{
    get_bool_typ, get_func_typ, get_number_typ, get_obj_typ, get_string_typ,
  };
  use crate::db::types::{
    Binder, BuiltinSchemaKind, FuncSignature, LazyTyp, TdBoundVariableTyp, TypParams, Variance,
  };
  use crate::syntax::diagnostic::TdDiagnosticKind;

  fn make_db() -> TypedownDatabase {
    TypedownDatabase {
      storage: QueryStorage::default(),
    }
  }

  /* infer_bindings */

  // a single bound variable gets bound to its matching argument type
  #[test]
  fn infer_bindings_should_bind_single_variable() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let bound_variable = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );

    let bindings = infer_bindings(
      &db,
      &[bound_variable.into()],
      std::slice::from_ref(&string_typ),
    );
    assert_eq!(
      bindings.get(&(Binder::BuiltinSchema(BuiltinSchemaKind::String), 0)),
      Some(&string_typ)
    );
  }

  // when the same variable appears with two different argument types, the binding widens to a sum
  #[test]
  fn infer_bindings_should_widen_to_sum_on_conflicting_arguments() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let bound_variable = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let variable: TdTypEnum = bound_variable.into();

    let bindings = infer_bindings(
      &db,
      &[variable.clone(), variable],
      &[string_typ, number_typ],
    );
    let inferred = bindings
      .get(&(Binder::BuiltinSchema(BuiltinSchemaKind::String), 0))
      .unwrap();
    assert!(
      matches!(inferred, TdTypEnum::TdSumTyp(_)),
      "expected sum type, got: {}",
      inferred.display_name(&db)
    );
  }

  // when the same variable appears twice with the same type, binding stays concrete (no sum)
  #[test]
  fn infer_bindings_should_not_widen_for_identical_arguments() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let bound_variable = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let variable: TdTypEnum = bound_variable.into();

    let bindings = infer_bindings(
      &db,
      &[variable.clone(), variable],
      &[string_typ.clone(), string_typ.clone()],
    );
    assert_eq!(
      bindings.get(&(Binder::BuiltinSchema(BuiltinSchemaKind::String), 0)),
      Some(&string_typ)
    );
  }

  // variables inside a function parameter type are inferred structurally
  #[test]
  fn infer_bindings_should_infer_variables_from_function_argument() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let bound_variable_t = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let bound_variable_u = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      1,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );

    // param: (T) -> U, arg: (String) -> Number
    let param_func =
      TdFuncTyp::get(&db, vec![bound_variable_t.into()], bound_variable_u.into()).into();
    let arg_func: TdTypEnum =
      TdFuncTyp::get(&db, vec![string_typ.clone()], number_typ.clone()).into();

    let bindings = infer_bindings(&db, &[param_func], &[arg_func]);
    assert_eq!(
      bindings.get(&(Binder::BuiltinSchema(BuiltinSchemaKind::String), 0)),
      Some(&string_typ)
    );
    assert_eq!(
      bindings.get(&(Binder::BuiltinSchema(BuiltinSchemaKind::String), 1)),
      Some(&number_typ)
    );
  }

  /* substitute_bound_variables */

  // substituting a simple bound variable replaces it with the bound type
  #[test]
  fn substitute_bound_variables_should_replace_simple_variable() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let bound_variable = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let bindings: HashMap<usize, LazyTyp> =
      HashMap::from_iter([(0, LazyTyp::eager(string_typ.clone()))]);

    let result = substitute_bound_variables(
      &db,
      &bound_variable.into(),
      &Binder::BuiltinSchema(BuiltinSchemaKind::String),
      &bindings,
    );
    assert_eq!(result, string_typ);
  }

  // substituting a variable in the return position of a function type works correctly
  #[test]
  fn substitute_bound_variables_should_replace_variable_in_function_return() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let bound_variable = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let bindings: HashMap<usize, LazyTyp> =
      HashMap::from_iter([(0, LazyTyp::eager(string_typ.clone()))]);

    // fn(String) -> T, substitute T=String
    let func_typ: TdTypEnum =
      TdFuncTyp::get(&db, vec![string_typ.clone()], bound_variable.into()).into();
    let result = substitute_bound_variables(
      &db,
      &func_typ,
      &Binder::BuiltinSchema(BuiltinSchemaKind::String),
      &bindings,
    );

    if let TdTypEnum::TdFuncTyp(func) = result {
      assert_eq!(
        func
          .value(&db)
          .signature
          .value(&db)
          .ret
          .clone()
          .resolve(&db)
          .unwrap(),
        string_typ
      );
    } else {
      panic!("expected function type");
    }
  }

  // substituting a variable inside a list element type works correctly
  #[test]
  fn substitute_bound_variables_should_replace_variable_in_list_element() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let bound_variable = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let bindings: HashMap<usize, LazyTyp> =
      HashMap::from_iter([(0, LazyTyp::eager(string_typ.clone()))]);

    // list[T], substitute T=String
    let list_typ: TdTypEnum =
      TdListTyp::new(&db, Some(LazyTyp::eager(bound_variable.into()))).into();
    let result = substitute_bound_variables(
      &db,
      &list_typ,
      &Binder::BuiltinSchema(BuiltinSchemaKind::String),
      &bindings,
    );

    if let TdTypEnum::TdListTyp(list) = result {
      let args = list.get_typ_args(&db);
      assert_eq!(args.len(), 1);
      assert_eq!(args[0], string_typ);
    } else {
      panic!("expected list type");
    }
  }

  /* contains_variable */

  // a bound variable type contains a variable
  #[test]
  fn contains_variable_should_return_true_for_bound_variable() {
    let db = make_db();
    let bound_variable = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let variable_typ: TdTypEnum = bound_variable.into();
    assert!(contains_variable(&db, &variable_typ));
  }

  // a concrete primitive type does not contain any variable
  #[test]
  fn contains_variable_should_return_false_for_concrete_type() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    assert!(!contains_variable(&db, &string_typ));
  }

  /* call_typ: infer + substitute */

  // calling a generic function <T>(T) -> T with String infers T=String and returns String
  #[test]
  fn call_typ_should_infer_and_substitute_single_variable() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let bound_variable_t = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let bound_variable_t_typ: TdTypEnum = bound_variable_t.into();

    let typ_params = TypParams::new(&db, vec![bound_variable_t], vec![]);
    let signature = FuncSignature::new(
      &db,
      Some(typ_params),
      vec![LazyTyp::eager(bound_variable_t_typ.clone())],
      LazyTyp::eager(bound_variable_t_typ),
    );
    let func = get_func_typ(&db, signature).get();

    let call_result = func.call_typ(&db, vec![string_typ.clone()]);
    assert!(call_result.diagnostics.is_empty());
    let instantiated = call_result.signature.unwrap();
    assert_eq!(
      instantiated.value(&db).ret.clone().resolve(&db).unwrap(),
      string_typ
    );
    assert_eq!(
      instantiated.value(&db).params.clone()[0]
        .resolve(&db)
        .unwrap(),
      string_typ
    );
  }

  // calling a generic function <T <: String>(T) -> T with Number emits a bound violation diagnostic
  #[test]
  fn call_typ_should_emit_diagnostic_on_bound_violation() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();

    let bound_variable_t = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(string_typ.clone()),
      Variance::Covariant,
    );
    let bound_variable_t_typ: TdTypEnum = bound_variable_t.into();

    let typ_params = TypParams::new(&db, vec![bound_variable_t], vec![]);
    let signature = FuncSignature::new(
      &db,
      Some(typ_params),
      vec![LazyTyp::eager(bound_variable_t_typ.clone())],
      LazyTyp::eager(bound_variable_t_typ),
    );
    let func = get_func_typ(&db, signature).get();

    let call_result = func.call_typ(&db, vec![number_typ]);
    assert!(
      !call_result.diagnostics.is_empty(),
      "expected bound violation diagnostic"
    );
    assert!(
      matches!(
        call_result.diagnostics[0],
        TdDiagnosticKind::TypArgBoundViolation { .. }
      ),
      "expected TypArgBoundViolation, got: {:?}",
      call_result.diagnostics[0]
    );
  }

  // an uninferred variable falls back to its upper bound in the call result
  #[test]
  fn call_typ_should_fall_back_to_upper_bound_for_uninferred_variable() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let obj_typ: TdTypEnum = get_obj_typ(&db).get().into();
    let bound_variable_t = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let bound_variable_u = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      1,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let bound_variable_t_typ: TdTypEnum = bound_variable_t.into();
    let bound_variable_u_typ: TdTypEnum = bound_variable_u.into();

    // <T, U>(T) -> U - U is not constrained by arguments
    let typ_params = TypParams::new(&db, vec![bound_variable_t, bound_variable_u], vec![]);
    let signature = FuncSignature::new(
      &db,
      Some(typ_params),
      vec![LazyTyp::eager(bound_variable_t_typ)],
      LazyTyp::eager(bound_variable_u_typ),
    );
    let func = get_func_typ(&db, signature).get();

    let call_result = func.call_typ(&db, vec![string_typ]);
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
      obj_typ
    );
  }

  /* iterative inference */

  // filter: <T>(list[T], (T) -> bool) -> list[T] - T is inferred from the list arg first
  // and then confirmed from the closure arg in a second round
  #[test]
  fn call_typ_should_infer_iteratively_when_closure_param_depends_on_list_arg() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let bool_typ: TdTypEnum = get_bool_typ(&db).get().into();
    let bound_variable_t = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let bound_variable_t_typ: TdTypEnum = bound_variable_t.into();

    let list_of_t: TdTypEnum =
      TdListTyp::new(&db, Some(LazyTyp::eager(bound_variable_t_typ.clone()))).into();
    let list_of_string: TdTypEnum =
      TdListTyp::new(&db, Some(LazyTyp::eager(string_typ.clone()))).into();
    let closure_of_t: TdTypEnum =
      TdFuncTyp::get(&db, vec![bound_variable_t_typ.clone()], bool_typ.clone()).into();
    let closure_of_string: TdTypEnum =
      TdFuncTyp::get(&db, vec![string_typ.clone()], bool_typ.clone()).into();

    // filter: <T>(list[T], (T) -> bool) -> list[T]
    let typ_params = TypParams::new(&db, vec![bound_variable_t], vec![]);
    let signature = FuncSignature::new(
      &db,
      Some(typ_params),
      vec![
        LazyTyp::eager(list_of_t.clone()),
        LazyTyp::eager(closure_of_t),
      ],
      LazyTyp::eager(list_of_t),
    );
    let func = get_func_typ(&db, signature).get();

    let call_result = func.call_typ(&db, vec![list_of_string.clone(), closure_of_string]);
    assert!(
      call_result.diagnostics.is_empty(),
      "unexpected diagnostics: {:?}",
      call_result.diagnostics
    );
    let instantiated = call_result.signature.unwrap();
    assert_eq!(
      instantiated
        .value(&db)
        .ret
        .clone()
        .resolve(&db)
        .unwrap()
        .display_name(&db),
      list_of_string.display_name(&db)
    );
    assert_eq!(
      instantiated.value(&db).params.clone()[0]
        .resolve(&db)
        .unwrap()
        .display_name(&db),
      list_of_string.display_name(&db)
    );
    assert_eq!(
      instantiated.value(&db).params.clone()[1]
        .resolve(&db)
        .unwrap()
        .display_name(&db),
      TdTypEnum::from(TdFuncTyp::get(
        &db,
        vec![string_typ.clone()],
        bool_typ.clone()
      ))
      .display_name(&db)
    );
  }

  // filter: <T>((T) -> bool, list[T]) - T is discoverable even when the list arg comes second
  #[test]
  fn call_typ_should_infer_iteratively_when_list_arg_comes_after_closure() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let bool_typ: TdTypEnum = get_bool_typ(&db).get().into();
    let bound_variable_t = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let bound_variable_t_typ: TdTypEnum = bound_variable_t.into();

    let list_of_t: TdTypEnum =
      TdListTyp::new(&db, Some(LazyTyp::eager(bound_variable_t_typ.clone()))).into();
    let list_of_string: TdTypEnum =
      TdListTyp::new(&db, Some(LazyTyp::eager(string_typ.clone()))).into();
    let closure_of_t: TdTypEnum =
      TdFuncTyp::get(&db, vec![bound_variable_t_typ.clone()], bool_typ.clone()).into();
    let closure_of_string: TdTypEnum =
      TdFuncTyp::get(&db, vec![string_typ.clone()], bool_typ.clone()).into();

    // filter: <T>((T) -> bool, list[T]) -> list[T]
    let typ_params = TypParams::new(&db, vec![bound_variable_t], vec![]);
    let signature = FuncSignature::new(
      &db,
      Some(typ_params),
      vec![
        LazyTyp::eager(closure_of_t),
        LazyTyp::eager(list_of_t.clone()),
      ],
      LazyTyp::eager(list_of_t),
    );
    let func = get_func_typ(&db, signature).get();

    let call_result = func.call_typ(&db, vec![closure_of_string, list_of_string.clone()]);
    assert!(
      call_result.diagnostics.is_empty(),
      "unexpected diagnostics: {:?}",
      call_result.diagnostics
    );
    let instantiated = call_result.signature.unwrap();
    assert_eq!(
      instantiated
        .value(&db)
        .ret
        .clone()
        .resolve(&db)
        .unwrap()
        .display_name(&db),
      list_of_string.display_name(&db)
    );
  }

  // ((x) -> (y) -> x)(number)("hello") - the return of the outer call is a function, calling that with string gives back number
  #[test]
  fn call_typ_should_support_nested_generic_closures() {
    let db = make_db();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();

    let bound_x = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Bool),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let bound_y = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );

    // inner closure: fn<T_y>(T_y) -> T_x
    let inner_typ_params = TypParams::new(&db, vec![bound_y], vec![]);
    let inner_sig = FuncSignature::new(
      &db,
      Some(inner_typ_params),
      vec![LazyTyp::eager(bound_y.into())],
      LazyTyp::eager(bound_x.into()),
    );
    let inner_closure: TdTypEnum = get_func_typ(&db, inner_sig).get().into();

    // outer closure: fn<T_x>(T_x) -> (fn<T_y>(T_y) -> T_x)
    let outer_typ_params = TypParams::new(&db, vec![bound_x], vec![]);
    let outer_sig = FuncSignature::new(
      &db,
      Some(outer_typ_params),
      vec![LazyTyp::eager(bound_x.into())],
      LazyTyp::eager(inner_closure),
    );
    let outer_func = get_func_typ(&db, outer_sig).get();

    // first call: outer_func(number) -> fn<T_y>(T_y) -> number
    let first_result = outer_func.call_typ(&db, vec![number_typ.clone()]);
    assert!(
      first_result.diagnostics.is_empty(),
      "unexpected diagnostics: {:?}",
      first_result.diagnostics
    );
    let first_sig = first_result
      .signature
      .expect("first call should return a signature");
    let first_ret = first_sig.value(&db).ret.clone().resolve(&db).unwrap();
    assert!(
      first_ret.as_td_func_typ().is_some(),
      "first call result should be a function, got {}",
      first_ret.display_name(&db)
    );

    // second call: first_ret(string) -> number
    let second_result = first_ret.call_typ(&db, vec![string_typ]);
    assert!(
      second_result.diagnostics.is_empty(),
      "unexpected diagnostics: {:?}",
      second_result.diagnostics
    );
    let second_sig = second_result
      .signature
      .expect("second call should return a signature");
    assert_eq!(
      second_sig
        .value(&db)
        .ret
        .clone()
        .resolve(&db)
        .unwrap()
        .display_name(&db),
      number_typ.display_name(&db),
      "second call result should be number"
    );
  }
}
