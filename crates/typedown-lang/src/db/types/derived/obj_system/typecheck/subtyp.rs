//! Shared type compatibility utilities for typechecking

use typedown_incremental::QueryDependencyId;

use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::{get_null_typ, get_obj_typ};
use crate::db::types::LitValue;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::fields_compatible;
use crate::db::types::{
  LazyTyp, TdExistentialVariableTyp, TdSchemaTyp, TdSumTyp, TdTypEnum, TypParams, Variance,
};

use super::substitute_bound_variables;
use crate::syntax::diagnostic::*;
use std::collections::{HashMap, HashSet};

/// Validate type arguments against type parameters for both arity and bounds
pub fn validate_typ_params(
  db: &TypedownDatabase,
  typ_params: Option<&TypParams>,
  args: &[LazyTyp],
) -> Vec<TdDiagnostic> {
  let expected_arity = typ_params.map_or(0, |param| param.len(db));
  if expected_arity != args.len() {
    return vec![
      TdDiagnosticKind::WrongTypArgCount {
        expected: expected_arity,
        got: args.len(),
      }
      .into_error(0, 0), // no syntax node, caller should map positions
    ];
  }

  let mut diagnostics = Vec::new();
  if let Some(params) = typ_params {
    let params_vec = params.value(db).params.clone();
    for (index, (param, arg)) in params_vec.iter().zip(args.iter()).enumerate() {
      if let Some(bound) = param.value(db).upper_bound.clone().resolve(db)
        && bound.as_td_obj_typ().is_none()
        && let Some(arg_typ) = arg.resolve(db)
        && !is_subtyp_of(db, &arg_typ, &bound)
      {
        diagnostics.push(
          TdDiagnosticKind::TypArgBoundViolation {
            name: format!("T{}", index),
            expected_bound: bound.display_name(db),
            got: arg_typ.display_name(db),
          }
          .into_error(0, 0), // no syntax node, caller should map positions
        );
      }
    }
  }
  diagnostics
}

/// Check if `subtype` is a subtype of `supertype`
pub fn is_subtyp_of(db: &TypedownDatabase, subtyp: &TdTypEnum, supertyp: &TdTypEnum) -> bool {
  let mut env = SubtypEnv::new();
  is_subtyp_of_env(db, subtyp, supertyp, &mut env)
}

// Witness environment for existential subtyping constraints
#[derive(Default)]
struct SubtypEnv<'db> {
  lower_bounds: HashMap<TdExistentialVariableTyp<'db>, Vec<TdTypEnum<'db>>>,
  upper_bounds: HashMap<TdExistentialVariableTyp<'db>, Vec<TdTypEnum<'db>>>,
}

impl<'db> SubtypEnv<'db> {
  fn new() -> Self {
    Self {
      lower_bounds: HashMap::new(),
      upper_bounds: HashMap::new(),
    }
  }

  fn add_lower_bound(
    &mut self,
    db: &'db TypedownDatabase,
    variable: TdExistentialVariableTyp<'db>,
    lower_bound: &TdTypEnum<'db>,
  ) -> bool {
    if let Some(upper_bounds) = self.upper_bounds.get(&variable).cloned() {
      for upper_bound in &upper_bounds {
        if !is_subtyp_of_env(db, lower_bound, upper_bound, self) {
          return false;
        }
      }
    }
    self
      .lower_bounds
      .entry(variable)
      .or_default()
      .push(lower_bound.clone());
    true
  }

  fn add_upper_bound(
    &mut self,
    db: &'db TypedownDatabase,
    variable: TdExistentialVariableTyp<'db>,
    upper_bound: &TdTypEnum<'db>,
  ) -> bool {
    if let Some(lower_bounds) = self.lower_bounds.get(&variable).cloned() {
      for lower_bound in &lower_bounds {
        if !is_subtyp_of_env(db, lower_bound, upper_bound, self) {
          return false;
        }
      }
    }
    self
      .upper_bounds
      .entry(variable)
      .or_default()
      .push(upper_bound.clone());
    true
  }
}

// Walk the nominal parent chain of `sub` to see if it reaches `sup` by identity
fn nominal_subtyp_of(db: &TypedownDatabase, subtyp: &TdSchemaTyp, supertyp: &TdSchemaTyp) -> bool {
  let target_id = supertyp.as_id();
  let mut current = subtyp.value(db).parent.clone();
  while let Some(typ) = current {
    if let TdTypEnum::TdSchemaTyp(parent) = &typ {
      if parent.as_id() == target_id {
        return true;
      }
      current = parent.value(db).parent.clone();
    } else {
      break;
    }
  }
  false
}

fn is_subtyp_of_env<'db>(
  db: &'db TypedownDatabase,
  subtyp: &TdTypEnum<'db>,
  supertyp: &TdTypEnum<'db>,
  env: &mut SubtypEnv<'db>,
) -> bool {
  // Phase 1: Check type constructor compatibility ignoring type arguments and parameter variance
  fn are_constructors_compatible<'db>(
    db: &'db TypedownDatabase,
    subtyp: &TdTypEnum<'db>, // INVARIANT: Due to sum type elimination, sub type cannot be a sum type here
    supertyp: &TdTypEnum<'db>,
    env: &mut SubtypEnv<'db>,
  ) -> bool {
    if subtyp.as_id() == supertyp.as_id() {
      return true;
    }
    debug_assert!(
      !subtyp.is_td_metatype_instance_typ()
        && !subtyp.is_td_free_variable_typ()
        && !subtyp.is_td_existential_typ(),
      "InstanceTyp/VariableTyp/ExistentialTyp must be handled in phase 0"
    );
    debug_assert!(
      !supertyp.is_td_metatype_instance_typ()
        && !supertyp.is_td_free_variable_typ()
        && !supertyp.is_td_existential_typ(),
      "InstanceTyp/VariableTyp/ExistentialTyp must be handled in phase 0"
    );
    match supertyp {
      TdTypEnum::TdObjTyp(_) | TdTypEnum::TdTypTyp(_) => true,
      TdTypEnum::TdNeverTyp(_) => false,
      // WARNING: This only works because subtype is not a sum type
      TdTypEnum::TdSumTyp(sum) => sum.value(db).members.iter().any(|member| {
        member
          .resolve(db)
          .is_some_and(|member| is_subtyp_of_env(db, subtyp, &member, env))
      }),
      TdTypEnum::TdLitTyp(_) => false,
      TdTypEnum::TdStringTyp(_) => {
        matches!(
          subtyp,
          TdTypEnum::TdLitTyp(lit)
            if matches!(lit.underlying_typ(db), TdTypEnum::TdStringTyp(_))
        ) || matches!(
          subtyp,
          TdTypEnum::TdDateTimeTyp(_)
            | TdTypEnum::TdDateTyp(_)
            | TdTypEnum::TdTimeTyp(_)
            | TdTypEnum::TdBlobTyp(_)
        )
      }
      TdTypEnum::TdNumberTyp(_) => matches!(
        subtyp,
        TdTypEnum::TdLitTyp(lit)
          if matches!(lit.underlying_typ(db), TdTypEnum::TdNumberTyp(_))
      ),
      TdTypEnum::TdBoolTyp(_) => matches!(
        subtyp,
        TdTypEnum::TdLitTyp(lit)
          if matches!(lit.underlying_typ(db), TdTypEnum::TdBoolTyp(_))
      ),
      TdTypEnum::TdListTyp(_) => matches!(subtyp, TdTypEnum::TdListTyp(_)),
      TdTypEnum::TdDictTyp(expected_dict) => match subtyp {
        TdTypEnum::TdDictTyp(_) => true,
        TdTypEnum::TdProductTyp(product) => {
          let value_typ = match expected_dict
            .value(db)
            .value_typ
            .as_ref()
            .and_then(|lit| lit.resolve(db))
          {
            Some(value_typ) => value_typ,
            None => return true,
          };
          product.get_fields(db).values().all(|field_lazy| {
            field_lazy
              .resolve(db)
              .is_some_and(|field_typ| is_subtyp_of_env(db, &field_typ, &value_typ, env))
          })
        }
        TdTypEnum::TdSchemaTyp(schema) => {
          let value_typ = match expected_dict
            .value(db)
            .value_typ
            .as_ref()
            .and_then(|lit| lit.resolve(db))
          {
            Some(value_typ) => value_typ,
            None => return true,
          };
          schema.get_fields(db).values().all(|field_lazy| {
            field_lazy
              .resolve(db)
              .is_some_and(|field_typ| is_subtyp_of_env(db, &field_typ, &value_typ, env))
          })
        }
        _ => false,
      },
      TdTypEnum::TdFuncTyp(_) => matches!(subtyp, TdTypEnum::TdFuncTyp(_)),
      TdTypEnum::TdProductTyp(expected_product_typ) => match subtyp {
        // Product to product: structural subtyping
        TdTypEnum::TdProductTyp(product_typ) => fields_compatible(
          db,
          &expected_product_typ.get_fields(db),
          &product_typ.get_fields(db),
        ),
        // Schema to product: allowed
        TdTypEnum::TdSchemaTyp(schema_typ) => fields_compatible(
          db,
          &expected_product_typ.get_fields(db),
          &schema_typ.get_fields(db),
        ),
        _ => false,
      },
      TdTypEnum::TdSchemaTyp(expected_schema_typ) => match subtyp {
        // Schema to schema: nominal via extends chain
        TdTypEnum::TdSchemaTyp(schema_typ) => {
          nominal_subtyp_of(db, schema_typ, expected_schema_typ)
        }
        // Product to schema: never
        _ => false,
      },
      TdTypEnum::TdBlobTyp(_) => {
        matches!(subtyp, TdTypEnum::TdBlobTyp(_) | TdTypEnum::TdStringTyp(_))
      }
      TdTypEnum::TdMathTyp(_)
      | TdTypEnum::TdDateTimeTyp(_)
      | TdTypEnum::TdDateTyp(_)
      | TdTypEnum::TdTimeTyp(_)
      | TdTypEnum::TdNullTyp(_) => false,
      TdTypEnum::TdIconTyp(_) => matches!(subtyp, TdTypEnum::TdIconTyp(_)),
      TdTypEnum::TdSchemaMetaTyp(_) => matches!(
        subtyp,
        TdTypEnum::TdLitTyp(lit)
          if matches!(lit.underlying_typ(db), TdTypEnum::TdSchemaMetaTyp(_))
      ),
      // Handled in phase 0, should not reach here
      TdTypEnum::TdMetatypeInstanceTyp(_)
      | TdTypEnum::TdComputedTyp(_)
      | TdTypEnum::TdFreeVariableTyp(_)
      | TdTypEnum::TdBoundVariableTyp(_)
      | TdTypEnum::TdExistentialTyp(_)
      | TdTypEnum::TdExistentialVariableTyp(_) => false,
    }
  }

  // Phase 2: Check type arguments and parameter variance between compatible constructors
  fn are_typ_args_compatible<'db>(
    db: &'db TypedownDatabase,
    subtyp: &TdTypEnum<'db>,
    supertyp: &TdTypEnum<'db>,
    env: &mut SubtypEnv<'db>,
  ) -> bool {
    match (subtyp, supertyp) {
      (TdTypEnum::TdListTyp(subtyp_list), TdTypEnum::TdListTyp(supertyp_list)) => {
        match (
          subtyp_list
            .element(db)
            .and_then(|element| element.resolve(db)),
          supertyp_list
            .element(db)
            .and_then(|element| element.resolve(db)),
        ) {
          (_, None) => true,
          (None, Some(_)) => false,
          (Some(subtyp_element), Some(supertyp_element)) => {
            is_subtyp_of_env(db, &subtyp_element, &supertyp_element, env)
          }
        }
      }
      (TdTypEnum::TdDictTyp(_), TdTypEnum::TdDictTyp(_)) => {
        let supertyp_args = supertyp.get_typ_args(db);
        if supertyp_args.is_empty() {
          return true;
        }
        let subtyp_args = subtyp.get_typ_args(db);
        if subtyp_args.is_empty() {
          return false;
        }
        subtyp_args
          .iter()
          .zip(supertyp_args.iter())
          .all(|(sub_arg, super_arg)| is_subtyp_of_env(db, sub_arg, super_arg, env))
      }
      (TdTypEnum::TdFuncTyp(subtyp_func), TdTypEnum::TdFuncTyp(supertyp_func)) => {
        let subtyp_signature = subtyp_func.value(db).signature;
        let supertyp_signature = supertyp_func.value(db).signature;
        let subtyp_params: Vec<TdTypEnum<'db>> = subtyp_signature
          .value(db)
          .params
          .iter()
          .filter_map(|param| param.resolve(db))
          .collect();
        let supertyp_params: Vec<TdTypEnum<'db>> = supertyp_signature
          .value(db)
          .params
          .iter()
          .filter_map(|param| param.resolve(db))
          .collect();
        if subtyp_params.len() != supertyp_params.len() {
          return false;
        }
        // Function parameters are contravariant: supertyp_param must be a subtype of subtyp_param
        for (subtyp_param, supertyp_param) in subtyp_params.iter().zip(supertyp_params.iter()) {
          if !is_subtyp_of_env(db, supertyp_param, subtyp_param, env) {
            return false;
          }
        }
        // Return type is covariant: subtype return type must be a subtype of supertype return type
        {
          let Some(sub_ret) = subtyp_signature.value(db).ret.resolve(db) else {
            return false;
          };
          let Some(super_ret) = supertyp_signature.value(db).ret.resolve(db) else {
            return false;
          };
          is_subtyp_of_env(db, &sub_ret, &super_ret, env)
        }
      }
      // Schema types with type params: check bindings using declared variance
      (TdTypEnum::TdSchemaTyp(sub_schema), TdTypEnum::TdSchemaTyp(super_schema)) => {
        let sub_params = sub_schema.value(db).schema_typ_params;
        let super_params = super_schema.value(db).schema_typ_params;
        match (sub_params, super_params) {
          // Both have typ_params: compare bindings per declared variance
          (Some(sub_typ_params), Some(super_typ_params)) => {
            let sub_bindings = &sub_typ_params.value(db).bindings;
            let super_bindings = &super_typ_params.value(db).bindings;
            let params = &super_typ_params.value(db).params;
            for (index, param) in params.iter().enumerate() {
              let Some(sub_binding) = sub_bindings.get(index).and_then(|lazy| lazy.resolve(db))
              else {
                continue;
              };
              let Some(super_binding) = super_bindings.get(index).and_then(|lazy| lazy.resolve(db))
              else {
                continue;
              };
              let variance = (*param).value(db).variance;
              match variance {
                Variance::Covariant => {
                  if !is_subtyp_of_env(db, &sub_binding, &super_binding, env) {
                    return false;
                  }
                }
                Variance::Contravariant => {
                  if !is_subtyp_of_env(db, &super_binding, &sub_binding, env) {
                    return false;
                  }
                }
                Variance::Invariant => {
                  if !is_subtyp_of_env(db, &sub_binding, &super_binding, env)
                    || !is_subtyp_of_env(db, &super_binding, &sub_binding, env)
                  {
                    return false;
                  }
                }
              }
            }
            true
          }
          // Super has no params: compatible
          (_, None) => true,
          // Sub has no params but super does: incompatible
          (None, Some(_)) => false,
        }
      }
      _ => true,
    }
  }

  // Phase 0: Special pre-check (computed types, instance types, variables, existentials)
  // Resolve computed types before structural comparison
  if let TdTypEnum::TdComputedTyp(computed) = subtyp {
    return match computed.try_resolve(db) {
      Some(resolved) => is_subtyp_of_env(db, &resolved, supertyp, env),
      None => false,
    };
  }
  if let TdTypEnum::TdComputedTyp(computed) = supertyp {
    return match computed.try_resolve(db) {
      Some(resolved) => is_subtyp_of_env(db, subtyp, &resolved, env),
      None => false,
    };
  }
  match (subtyp, supertyp) {
    // metatype_instance<T> on sub side (including when both sides are instance)
    (TdTypEnum::TdMetatypeInstanceTyp(sub_instance_typ), _) => {
      match &sub_instance_typ.value(db).inner {
        // metatype_instance<lit<X>>: unwrap to X
        TdTypEnum::TdLitTyp(lit) => match &lit.value(db).value {
          LitValue::Typ(unwrapped) => is_subtyp_of_env(db, unwrapped, supertyp, env),
          _ => is_subtyp_of_env(db, &lit.underlying_typ(db), supertyp, env),
        },
        // metatype_instance<schema_meta>: sum of all schema types
        TdTypEnum::TdSchemaMetaTyp(_) => match supertyp {
          // subtype of obj and type (top types)
          TdTypEnum::TdObjTyp(_) | TdTypEnum::TdTypTyp(_) => true,
          // subtype of metatype_instance<schema_meta|type|obj> (same or wider)
          TdTypEnum::TdMetatypeInstanceTyp(super_instance_typ) => matches!(
            &super_instance_typ.value(db).inner,
            TdTypEnum::TdSchemaMetaTyp(_) | TdTypEnum::TdTypTyp(_) | TdTypEnum::TdObjTyp(_)
          ),
          _ => false,
        },
        // metatype_instance<type>: all values (every value has a type)
        // metatype_instance<obj>: all values (every value is an obj)
        // These are equivalent
        TdTypEnum::TdTypTyp(_) | TdTypEnum::TdObjTyp(_) => match supertyp {
          // subtype of obj and type (top types)
          TdTypEnum::TdObjTyp(_) | TdTypEnum::TdTypTyp(_) => true,
          // subtype of metatype_instance<type|obj> (equivalent)
          TdTypEnum::TdMetatypeInstanceTyp(super_instance_typ) => matches!(
            &super_instance_typ.value(db).inner,
            TdTypEnum::TdTypTyp(_) | TdTypEnum::TdObjTyp(_)
          ),
          _ => false,
        },
        // metatype_instance<never>: uninhabited, subtype of everything
        TdTypEnum::TdNeverTyp(_) => true,
        // metatype_instance<instance<T>>: recurse
        TdTypEnum::TdMetatypeInstanceTyp(_) => {
          is_subtyp_of_env(db, &sub_instance_typ.value(db).inner, supertyp, env)
        }
        // metatype_instance<variable/existential>: unresolvable, treat as obj
        TdTypEnum::TdFreeVariableTyp(_)
        | TdTypEnum::TdBoundVariableTyp(_)
        | TdTypEnum::TdExistentialTyp(_)
        | TdTypEnum::TdExistentialVariableTyp(_) => {
          is_subtyp_of_env(db, &get_obj_typ(db).get().into(), supertyp, env)
        }
        // metatype_instance of non-metatype is never (uninhabited), subtype of everything
        _ => true,
      }
    }
    // metatype_instance<T> on super side
    (_, TdTypEnum::TdMetatypeInstanceTyp(super_instance_typ)) => {
      // Free variables delegate to upper bound before metatype_instance check
      if let TdTypEnum::TdFreeVariableTyp(free_sub) = subtyp {
        return if let Some(upper) = (*free_sub)
          .value(db)
          .bound_origin
          .value(db)
          .upper_bound
          .resolve(db)
        {
          is_subtyp_of_env(db, &upper, supertyp, env)
        } else {
          false
        };
      }
      match &super_instance_typ.value(db).inner {
        // metatype_instance<lit<X>>: sub must be subtype of X
        TdTypEnum::TdLitTyp(lit) => match &lit.value(db).value {
          LitValue::Typ(unwrapped) => is_subtyp_of_env(db, subtyp, unwrapped, env),
          _ => is_subtyp_of_env(db, subtyp, &lit.underlying_typ(db), env),
        },
        // metatype_instance<schema_meta>: sub must be a schema type
        TdTypEnum::TdSchemaMetaTyp(_) => subtyp.as_td_schema_typ().is_some(),
        // metatype_instance<type|obj>: all values (every value has a type, every type is an obj)
        TdTypEnum::TdTypTyp(_) | TdTypEnum::TdObjTyp(_) => true,
        // metatype_instance<never>: nothing
        TdTypEnum::TdNeverTyp(_) => false,
        // metatype_instance<instance<T>>: recurse
        TdTypEnum::TdMetatypeInstanceTyp(_) => {
          is_subtyp_of_env(db, subtyp, &super_instance_typ.value(db).inner, env)
        }
        // metatype_instance<variable/existential>: unresolvable
        TdTypEnum::TdFreeVariableTyp(_)
        | TdTypEnum::TdBoundVariableTyp(_)
        | TdTypEnum::TdExistentialTyp(_)
        | TdTypEnum::TdExistentialVariableTyp(_) => false,
        // metatype_instance of non-metatype is never, nothing is its subtype
        _ => false,
      }
    }
    /* Bound variables: delegate to upper bound */
    (TdTypEnum::TdBoundVariableTyp(bound_sub), _) => {
      if let Some(upper) = (*bound_sub).value(db).upper_bound.resolve(db) {
        is_subtyp_of_env(db, &upper, supertyp, env)
      } else {
        false
      }
    }
    (_, TdTypEnum::TdBoundVariableTyp(_)) => false,

    /* Free variables: from closure param inference, delegate to upper bound */
    (TdTypEnum::TdFreeVariableTyp(free_sub), _) => {
      if subtyp == supertyp {
        return true;
      }
      if let Some(upper) = (*free_sub)
        .value(db)
        .bound_origin
        .value(db)
        .upper_bound
        .resolve(db)
      {
        is_subtyp_of_env(db, &upper, supertyp, env)
      } else {
        false
      }
    }
    (_, TdTypEnum::TdFreeVariableTyp(_)) => false,

    /* Existential variables: witness variables from opened existentials */
    (TdTypEnum::TdExistentialVariableTyp(existential_sub), _) => {
      if subtyp == supertyp {
        return true;
      }
      env.add_upper_bound(db, *existential_sub, supertyp)
    }
    (_, TdTypEnum::TdExistentialVariableTyp(existential_super)) => {
      env.add_lower_bound(db, *existential_super, subtyp)
    }

    /* Existential types */
    // (exists T1 <: S1. P1[T1]) <: (exists T2 <: S2. P2[T2])
    // Special case of the below, can be merged
    (TdTypEnum::TdExistentialTyp(existential_subtyp), TdTypEnum::TdExistentialTyp(_)) => {
      existential_subtyp
        .value(db)
        .body
        .clone()
        .and_then(|body| body.resolve(db))
        .is_some_and(|body| is_subtyp_of_env(db, &body, supertyp, env))
    }
    // (exists T1 <: S1. P1[T1]) <: P2[T2]
    // P1[T1] must be <: P2[T2] for all T1 <: S1
    // Body is already unwrapped due to the type variable invariant
    (TdTypEnum::TdExistentialTyp(existential_subtyp), supertyp) => existential_subtyp
      .value(db)
      .body
      .clone()
      .and_then(|body| body.resolve(db))
      .is_some_and(|body| is_subtyp_of_env(db, &body, supertyp, env)),
    (subtyp, TdTypEnum::TdExistentialTyp(existential_supertyp)) => {
      // Open the existential: instantiate bound variables to existential variables
      let params = existential_supertyp
        .value(db)
        .typ_params
        .value(db)
        .params
        .clone();
      let Some(body) = existential_supertyp
        .value(db)
        .body
        .clone()
        .and_then(|body| body.resolve(db))
      else {
        return false;
      };
      let mut bindings: hashbrown::HashMap<usize, LazyTyp<'db>> = hashbrown::HashMap::new();
      for bound_variable in &params {
        let index = (*bound_variable).value(db).offset;
        let upper_bound = (*bound_variable).value(db).upper_bound.clone();
        let existential_variable =
          TdExistentialVariableTyp::new(db, *existential_supertyp, index, upper_bound.clone());
        bindings.insert(index, LazyTyp::eager(existential_variable.into()));
        if let Some(resolved_bound) = upper_bound.resolve(db) {
          env
            .upper_bounds
            .entry(existential_variable)
            .or_default()
            .push(resolved_bound);
        }
      }
      let opened_body = if let Some(first_param) = params.first() {
        let target_binder = (*first_param).value(db).binder.clone();
        substitute_bound_variables(db, &body, &target_binder, &bindings)
      } else {
        body
      };
      is_subtyp_of_env(db, subtyp, &opened_body, env)
    }
    _ => {
      if subtyp.as_td_never_typ().is_some() {
        return true;
      }

      // Sum type elimination
      if let Some(sum) = subtyp.as_td_sum_typ() {
        return sum.value(db).members.iter().all(|member| {
          member
            .resolve(db)
            .is_some_and(|typ| is_subtyp_of_env(db, &typ, supertyp, env))
        });
      }

      // It's sensible that subtype cannot be a sum type here

      // Phase 1: Type constructor compatibility check
      if !are_constructors_compatible(db, subtyp, supertyp, env) {
        return false;
      }

      // Phase 2: Same-nature parameter and variance check
      are_typ_args_compatible(db, subtyp, supertyp, env)
    }
  }
}

// Wrap a type in Sum(T, null)
pub fn make_nullable<'db>(db: &'db TypedownDatabase, typ: TdTypEnum<'db>) -> TdTypEnum<'db> {
  let null_typ: TdTypEnum = get_null_typ(db).get().into();
  let members = HashSet::from([LazyTyp::eager(typ), LazyTyp::eager(null_typ)]);
  TdSumTyp::new(db, members).into()
}

// Check if a type includes null
pub fn is_nullable(db: &TypedownDatabase, typ: &TdTypEnum) -> bool {
  if typ.as_td_null_typ().is_some() {
    return true;
  }
  if let Some(sum) = typ.as_td_sum_typ() {
    return sum
      .value(db)
      .members
      .iter()
      .filter_map(|member| member.resolve(db))
      .any(|typ| is_nullable(db, &typ));
  }
  false
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
  use crate::db::derived::get_builtin_typs::{
    get_bool_typ, get_date_typ, get_datetime_typ, get_dict_typ, get_list_typ, get_lit_typ,
    get_never_typ, get_null_typ, get_number_typ, get_obj_typ, get_schema_meta_typ, get_string_typ,
    get_sum_typ, get_time_typ, get_typ_typ,
  };
  use crate::db::derived::name_resolver::file_symbol::file_symbol;
  use crate::db::types::{Binder, BuiltinSchemaKind};
  use crate::db::types::{
    LazyTyp, LitValue, TdBoundVariableTyp, TdExistentialTyp, TdFreeVariableTyp, TdFuncTyp,
    TdProductTyp, TdSchemaTyp, Variance, make_property_descriptors,
  };
  use crate::db::{QueryStorage, TypedownDatabase};
  use crate::tests::utils::fixture::load_local_vault;
  use std::collections::BTreeMap;
  use typedown_types::istr::IStr;

  fn make_db() -> TypedownDatabase {
    TypedownDatabase {
      storage: QueryStorage::default(),
    }
  }

  fn create_lit_string<'a>(db: &'a TypedownDatabase, value: &str) -> TdTypEnum<'a> {
    get_lit_typ(db, LitValue::String(value.to_string()))
      .get()
      .into()
  }

  fn create_lit_number<'a>(db: &'a TypedownDatabase, value: &str) -> TdTypEnum<'a> {
    get_lit_typ(db, LitValue::Number(value.to_string()))
      .get()
      .into()
  }

  fn create_sum_typ<'a>(db: &'a TypedownDatabase, members: Vec<TdTypEnum<'a>>) -> TdTypEnum<'a> {
    get_sum_typ(db, members.into_iter().map(LazyTyp::eager).collect())
      .get()
      .into()
  }

  /* simple type identity and cross-type rejection */

  // same simple type is a subtype of itself
  #[test]
  fn simple_typ_should_be_subtype_of_itself() {
    let db = make_db();
    let string: TdTypEnum = get_string_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &string, &string));
  }

  // a different simple type is not a subtype
  #[test]
  fn simple_typ_should_not_be_subtype_of_different_simple_typ() {
    let db = make_db();
    let string: TdTypEnum = get_string_typ(&db).get().into();
    let number: TdTypEnum = get_number_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &number, &string));
  }

  /* literal vs simple */

  // a string literal is a subtype of string
  #[test]
  fn lit_string_should_be_subtype_of_string_typ() {
    let db = make_db();
    let string: TdTypEnum = get_string_typ(&db).get().into();
    let lit = create_lit_string(&db, "hello");
    assert!(is_subtyp_of(&db, &lit, &string));
  }

  #[test]
  fn lit_string_should_not_be_subtype_of_number_typ() {
    let db = make_db();
    let number: TdTypEnum = get_number_typ(&db).get().into();
    let lit = create_lit_string(&db, "hello");
    assert!(!is_subtyp_of(&db, &lit, &number));
  }

  /* literal vs literal */

  // same literal value is a subtype of itself
  #[test]
  fn lit_should_be_subtype_of_same_lit_value() {
    let db = make_db();
    let lit1 = create_lit_string(&db, "draft");
    let lit2 = create_lit_string(&db, "draft");
    assert!(is_subtyp_of(&db, &lit2, &lit1));
  }

  // different literal values are not subtypes of each other
  #[test]
  fn lit_should_not_be_subtype_of_different_lit_value() {
    let db = make_db();
    let lit1 = create_lit_string(&db, "draft");
    let lit2 = create_lit_string(&db, "published");
    assert!(!is_subtyp_of(&db, &lit2, &lit1));
  }

  /* never: bottom type */

  // never is a subtype of everything; nothing else is a subtype of never
  #[test]
  fn never_should_be_subtype_of_any_and_reject_all_supertypes() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let never_typ: TdTypEnum = get_never_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &string_typ, &never_typ));
    assert!(is_subtyp_of(&db, &never_typ, &string_typ));
  }

  #[test]
  fn lit_number_should_be_subtype_of_number_typ() {
    let db = make_db();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let lit = create_lit_number(&db, "42");
    assert!(is_subtyp_of(&db, &lit, &number_typ));
  }

  #[test]
  fn lit_number_should_not_be_subtype_of_string_typ() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let lit_typ = create_lit_number(&db, "42");
    assert!(!is_subtyp_of(&db, &lit_typ, &string_typ));
  }

  #[test]
  fn string_typ_should_accept_string_lit() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let lit_typ: TdTypEnum = get_lit_typ(&db, LitValue::String("hello".to_string()))
      .get()
      .into();
    assert!(is_subtyp_of(&db, &lit_typ, &string_typ));
  }

  #[test]
  fn number_typ_should_accept_number_lit() {
    let db = make_db();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let lit_typ: TdTypEnum = get_lit_typ(&db, LitValue::Number("42".to_string()))
      .get()
      .into();
    assert!(is_subtyp_of(&db, &lit_typ, &number_typ));
  }

  #[test]
  fn bool_typ_should_accept_bool_lit() {
    let db = make_db();
    let bool_typ: TdTypEnum = get_bool_typ(&db).get().into();
    let lit_typ: TdTypEnum = get_lit_typ(&db, LitValue::Bool(true)).get().into();
    assert!(is_subtyp_of(&db, &lit_typ, &bool_typ));
  }

  #[test]
  fn string_typ_should_reject_number_lit() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let lit_typ: TdTypEnum = get_lit_typ(&db, LitValue::Number("42".to_string()))
      .get()
      .into();
    assert!(!is_subtyp_of(&db, &lit_typ, &string_typ));
  }

  #[test]
  fn same_value_lits_should_be_mutually_subtypes() {
    let db = make_db();
    let lit_typ1: TdTypEnum = get_lit_typ(&db, LitValue::String("draft".to_string()))
      .get()
      .into();
    let lit_typ2: TdTypEnum = get_lit_typ(&db, LitValue::String("draft".to_string()))
      .get()
      .into();
    assert!(is_subtyp_of(&db, &lit_typ2, &lit_typ1));
  }

  #[test]
  fn different_value_lits_should_not_be_subtypes() {
    let db = make_db();
    let lit_typ1: TdTypEnum = get_lit_typ(&db, LitValue::String("draft".to_string()))
      .get()
      .into();
    let lit_typ2: TdTypEnum = get_lit_typ(&db, LitValue::String("published".to_string()))
      .get()
      .into();
    assert!(!is_subtyp_of(&db, &lit_typ2, &lit_typ1));
  }

  /* sum type subtyping */

  // a member type is a subtype of the sum
  #[test]
  fn sum_typ_should_accept_member_typ() {
    let db = make_db();
    let string_or_number_typ = create_sum_typ(
      &db,
      vec![
        get_string_typ(&db).get().into(),
        get_number_typ(&db).get().into(),
      ],
    );
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &string_typ, &string_or_number_typ));
  }

  #[test]
  fn sum_typ_should_reject_non_member_typ() {
    let db = make_db();
    let string_or_number_typ = create_sum_typ(
      &db,
      vec![
        get_string_typ(&db).get().into(),
        get_number_typ(&db).get().into(),
      ],
    );
    let boolean_typ: TdTypEnum = get_bool_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &boolean_typ, &string_or_number_typ));
  }

  #[test]
  fn sum_typ_should_accept_lit_of_member_typ() {
    let db = make_db();
    let string_or_number_typ = create_sum_typ(
      &db,
      vec![
        get_string_typ(&db).get().into(),
        get_number_typ(&db).get().into(),
      ],
    );
    let lit = create_lit_string(&db, "hello");
    assert!(is_subtyp_of(&db, &lit, &string_or_number_typ));
  }

  #[test]
  fn sum_typ_should_accept_narrower_sum() {
    let db = make_db();
    let string_or_number_typ = create_sum_typ(
      &db,
      vec![
        get_string_typ(&db).get().into(),
        get_number_typ(&db).get().into(),
      ],
    );
    let just_string_typ = create_sum_typ(&db, vec![get_string_typ(&db).get().into()]);
    assert!(is_subtyp_of(&db, &just_string_typ, &string_or_number_typ));
  }

  #[test]
  fn sum_typ_should_reject_wider_sum() {
    let db = make_db();
    let just_string_typ = create_sum_typ(&db, vec![get_string_typ(&db).get().into()]);
    let string_or_number_typ = create_sum_typ(
      &db,
      vec![
        get_string_typ(&db).get().into(),
        get_number_typ(&db).get().into(),
      ],
    );
    assert!(!is_subtyp_of(&db, &string_or_number_typ, &just_string_typ));
  }

  /* nullable (sum with null) */

  // null is a subtype of a nullable type
  #[test]
  fn nullable_typ_should_accept_null() {
    let db = make_db();
    let nullable_string_typ = create_sum_typ(
      &db,
      vec![
        get_string_typ(&db).get().into(),
        get_null_typ(&db).get().into(),
      ],
    );
    let null_typ: TdTypEnum = get_null_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &null_typ, &nullable_string_typ));
  }

  #[test]
  fn nullable_typ_should_accept_base_type() {
    let db = make_db();
    let nullable_string_typ = create_sum_typ(
      &db,
      vec![
        get_string_typ(&db).get().into(),
        get_null_typ(&db).get().into(),
      ],
    );
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &string_typ, &nullable_string_typ));
  }

  #[test]
  fn non_nullable_typ_should_reject_null() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let null_typ: TdTypEnum = get_null_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &null_typ, &string_typ));
  }

  /* never: assignable to all concrete types */

  // never is a subtype of any concrete type
  #[test]
  fn never_should_be_subtype_of_any_concrete_typ() {
    let db = make_db();
    let never_typ: TdTypEnum = get_never_typ(&db).get().into();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let boolean_typ: TdTypEnum = get_bool_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &never_typ, &string_typ));
    assert!(is_subtyp_of(&db, &never_typ, &number_typ));
    assert!(is_subtyp_of(&db, &never_typ, &boolean_typ));
  }

  #[test]
  fn never_should_be_subtype_of_sum_typ() {
    let db = make_db();
    let never_typ: TdTypEnum = get_never_typ(&db).get().into();
    let string_or_number_typ = create_sum_typ(
      &db,
      vec![
        get_string_typ(&db).get().into(),
        get_number_typ(&db).get().into(),
      ],
    );
    assert!(is_subtyp_of(&db, &never_typ, &string_or_number_typ));
  }

  #[test]
  fn no_concrete_typ_should_be_subtype_of_never() {
    let db = make_db();
    let never_typ: TdTypEnum = get_never_typ(&db).get().into();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &string_typ, &never_typ));
  }

  /* literal sum (enum) */

  // a matching literal is a subtype of the literal-sum enum
  #[test]
  fn literal_sum_should_accept_matching_literal() {
    let db = make_db();
    let status_typ = create_sum_typ(
      &db,
      vec![
        create_lit_string(&db, "draft"),
        create_lit_string(&db, "published"),
      ],
    );
    let draft_typ = create_lit_string(&db, "draft");
    assert!(is_subtyp_of(&db, &draft_typ, &status_typ));
  }

  #[test]
  fn literal_sum_should_reject_non_matching_literal() {
    let db = make_db();
    let status_typ = create_sum_typ(
      &db,
      vec![
        create_lit_string(&db, "draft"),
        create_lit_string(&db, "published"),
      ],
    );
    let archived_typ = create_lit_string(&db, "archived");
    assert!(!is_subtyp_of(&db, &archived_typ, &status_typ));
  }

  // string accepts a sum of string literals (all members widen to string)
  #[test]
  fn string_typ_should_accept_sum_of_string_literals() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let status_typ = create_sum_typ(
      &db,
      vec![
        create_lit_string(&db, "draft"),
        create_lit_string(&db, "published"),
      ],
    );
    assert!(is_subtyp_of(&db, &status_typ, &string_typ));
  }

  // string rejects a sum that includes a non-string member
  #[test]
  fn string_typ_should_reject_mixed_sum() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let mixed_typ = create_sum_typ(
      &db,
      vec![
        create_lit_string(&db, "draft"),
        get_number_typ(&db).get().into(),
      ],
    );
    assert!(!is_subtyp_of(&db, &mixed_typ, &string_typ));
  }

  /* list type covariance */

  // list[T] is a subtype of list[T] (identity)
  #[test]
  fn list_typ_should_accept_same_element_typ() {
    let db = make_db();
    let list_string_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).get().into())])
      .value(&db)
      .typ
      .clone();
    let list_string_typ2: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).get().into())])
      .value(&db)
      .typ
      .clone();
    assert!(is_subtyp_of(&db, &list_string_typ2, &list_string_typ));
  }

  #[test]
  fn list_typ_should_accept_covariant_element_typ() {
    let db = make_db();
    let list_string_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).get().into())])
      .value(&db)
      .typ
      .clone();
    let list_lit_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(create_lit_string(&db, "hello"))])
      .value(&db)
      .typ
      .clone();
    assert!(is_subtyp_of(&db, &list_lit_typ, &list_string_typ));
  }

  #[test]
  fn list_typ_should_reject_wider_element_typ() {
    let db = make_db();
    let list_string_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).get().into())])
      .value(&db)
      .typ
      .clone();
    let list_lit_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(create_lit_string(&db, "hello"))])
      .value(&db)
      .typ
      .clone();
    assert!(!is_subtyp_of(&db, &list_string_typ, &list_lit_typ));
  }

  #[test]
  fn list_typ_should_reject_different_element_typ() {
    let db = make_db();
    let list_string_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).get().into())])
      .value(&db)
      .typ
      .clone();
    let list_number_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(get_number_typ(&db).get().into())])
      .value(&db)
      .typ
      .clone();
    assert!(!is_subtyp_of(&db, &list_number_typ, &list_string_typ));
  }

  #[test]
  fn untyped_list_should_accept_any_typed_list() {
    let db = make_db();
    let untyped: TdTypEnum = get_list_typ(&db).get().into();
    let list_string_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).get().into())])
      .value(&db)
      .typ
      .clone();
    assert!(is_subtyp_of(&db, &list_string_typ, &untyped));
  }

  #[test]
  fn typed_list_should_reject_untyped_list() {
    let db = make_db();
    let untyped: TdTypEnum = get_list_typ(&db).get().into();
    let list_string_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).get().into())])
      .value(&db)
      .typ
      .clone();
    assert!(!is_subtyp_of(&db, &untyped, &list_string_typ));
  }

  /* dict type covariance */

  // dict[K, V] is a subtype of dict[K, V] (identity)
  #[test]
  fn dict_typ_should_accept_same_value_typ() {
    let db = make_db();
    let dict_string_typ: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(get_string_typ(&db).get().into()),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        ],
      )
      .value(&db)
      .typ
      .clone();
    let dict_string_typ2: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(get_string_typ(&db).get().into()),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        ],
      )
      .value(&db)
      .typ
      .clone();
    assert!(is_subtyp_of(&db, &dict_string_typ2, &dict_string_typ));
  }

  #[test]
  fn dict_typ_should_accept_covariant_key_and_value_typs() {
    let db = make_db();
    let dict_string_typ: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(get_string_typ(&db).get().into()),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        ],
      )
      .value(&db)
      .typ
      .clone();
    let dict_lit_typ: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(create_lit_string(&db, "key")),
          LazyTyp::eager(create_lit_string(&db, "value")),
        ],
      )
      .value(&db)
      .typ
      .clone();
    assert!(is_subtyp_of(&db, &dict_lit_typ, &dict_string_typ));
  }

  #[test]
  fn dict_typ_should_reject_wider_value_typ() {
    let db = make_db();
    let dict_string_typ: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(get_string_typ(&db).get().into()),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        ],
      )
      .value(&db)
      .typ
      .clone();
    let dict_lit_typ: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(create_lit_string(&db, "key")),
          LazyTyp::eager(create_lit_string(&db, "value")),
        ],
      )
      .value(&db)
      .typ
      .clone();
    assert!(!is_subtyp_of(&db, &dict_string_typ, &dict_lit_typ));
  }

  #[test]
  fn dict_typ_should_reject_different_value_typ() {
    let db = make_db();
    let dict_string_typ: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(get_string_typ(&db).get().into()),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        ],
      )
      .value(&db)
      .typ
      .clone();
    let dict_number_typ: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(get_string_typ(&db).get().into()),
          LazyTyp::eager(get_number_typ(&db).get().into()),
        ],
      )
      .value(&db)
      .typ
      .clone();
    assert!(!is_subtyp_of(&db, &dict_number_typ, &dict_string_typ));
  }

  #[test]
  fn untyped_dict_should_accept_any_typed_dict() {
    let db = make_db();
    let untyped: TdTypEnum = get_dict_typ(&db).get().into();
    let dict_string_typ: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(get_string_typ(&db).get().into()),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        ],
      )
      .value(&db)
      .typ
      .clone();
    assert!(is_subtyp_of(&db, &dict_string_typ, &untyped));
  }

  #[test]
  fn typed_dict_should_reject_untyped_dict() {
    let db = make_db();
    let untyped: TdTypEnum = get_dict_typ(&db).get().into();
    let dict_string_typ: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(get_string_typ(&db).get().into()),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        ],
      )
      .value(&db)
      .typ
      .clone();
    assert!(!is_subtyp_of(&db, &untyped, &dict_string_typ));
  }

  /* string subsumes date/time types */

  // date is a subtype of string
  #[test]
  fn date_typ_should_be_subtype_of_string_typ() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let date_typ: TdTypEnum = get_date_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &date_typ, &string_typ));
  }

  #[test]
  fn datetime_typ_should_be_subtype_of_string_typ() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let datetime_typ: TdTypEnum = get_datetime_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &datetime_typ, &string_typ));
  }

  #[test]
  fn time_typ_should_be_subtype_of_string_typ() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let time_typ: TdTypEnum = get_time_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &time_typ, &string_typ));
  }

  #[test]
  fn date_typ_should_not_accept_string_typ() {
    let db = make_db();
    let date_typ: TdTypEnum = get_date_typ(&db).get().into();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &string_typ, &date_typ));
  }

  /* product type structural subtyping */

  // product with identical fields is a subtype
  #[test]
  fn product_typ_should_accept_matching_product() {
    let db = make_db();
    let expected_typ: TdTypEnum = TdProductTyp::new(
      &db,
      None,
      BTreeMap::from([(
        IStr::new("name"),
        LazyTyp::eager(get_string_typ(&db).get().into()),
      )]),
    )
    .into();
    let actual_typ: TdTypEnum = TdProductTyp::new(
      &db,
      None,
      BTreeMap::from([(
        IStr::new("name"),
        LazyTyp::eager(get_string_typ(&db).get().into()),
      )]),
    )
    .into();
    assert!(is_subtyp_of(&db, &actual_typ, &expected_typ));
  }

  #[test]
  fn product_typ_should_reject_missing_required_field() {
    let db = make_db();
    let expected_typ: TdTypEnum = TdProductTyp::new(
      &db,
      None,
      BTreeMap::from([(
        IStr::new("name"),
        LazyTyp::eager(get_string_typ(&db).get().into()),
      )]),
    )
    .into();
    let actual_typ: TdTypEnum = TdProductTyp::new(&db, None, BTreeMap::new()).into();
    assert!(!is_subtyp_of(&db, &actual_typ, &expected_typ));
  }

  #[test]
  fn product_typ_should_accept_missing_nullable_field() {
    let db = make_db();
    let nullable_string = create_sum_typ(
      &db,
      vec![
        get_string_typ(&db).get().into(),
        get_null_typ(&db).get().into(),
      ],
    );
    let expected_typ: TdTypEnum = TdProductTyp::new(
      &db,
      None,
      BTreeMap::from([(IStr::new("name"), LazyTyp::eager(nullable_string))]),
    )
    .into();
    let actual_typ: TdTypEnum = TdProductTyp::new(&db, None, BTreeMap::new()).into();
    assert!(is_subtyp_of(&db, &actual_typ, &expected_typ));
  }

  #[test]
  fn product_typ_should_reject_wrong_field_type() {
    let db = make_db();
    let expected_typ: TdTypEnum = TdProductTyp::new(
      &db,
      None,
      BTreeMap::from([(
        IStr::new("name"),
        LazyTyp::eager(get_string_typ(&db).get().into()),
      )]),
    )
    .into();
    let actual_typ: TdTypEnum = TdProductTyp::new(
      &db,
      None,
      BTreeMap::from([(
        IStr::new("name"),
        LazyTyp::eager(get_number_typ(&db).get().into()),
      )]),
    )
    .into();
    assert!(!is_subtyp_of(&db, &actual_typ, &expected_typ));
  }

  // product with extra fields is a subtype (structural width)
  #[test]
  fn product_typ_should_accept_superset_of_fields() {
    let db = make_db();
    let expected_typ: TdTypEnum = TdProductTyp::new(
      &db,
      None,
      BTreeMap::from([(
        IStr::new("name"),
        LazyTyp::eager(get_string_typ(&db).get().into()),
      )]),
    )
    .into();
    let actual_typ: TdTypEnum = TdProductTyp::new(
      &db,
      None,
      BTreeMap::from([
        (
          IStr::new("name"),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        ),
        (
          IStr::new("age"),
          LazyTyp::eager(get_number_typ(&db).get().into()),
        ),
      ]),
    )
    .into();
    assert!(is_subtyp_of(&db, &actual_typ, &expected_typ));
  }

  /* schema vs product cross-typing */

  // schema is assignable to a matching product but the reverse is not
  #[test]
  fn schema_typ_should_be_assignable_to_matching_product_typ() {
    let db = make_db();
    let schema_typ: TdTypEnum = TdSchemaTyp::new(
      &db,
      "Test".to_string(),
      BTreeMap::new(),
      make_property_descriptors(
        &db,
        BTreeMap::from([(
          IStr::new("name"),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        )]),
      ),
      BTreeMap::new(),
      None,
      None,
    )
    .into();
    let product_typ: TdTypEnum = TdProductTyp::new(
      &db,
      None,
      BTreeMap::from([(
        IStr::new("name"),
        LazyTyp::eager(get_string_typ(&db).get().into()),
      )]),
    )
    .into();
    // Schema is assignable to a matching product
    assert!(is_subtyp_of(&db, &schema_typ, &product_typ));
    // Product is NOT assignable to schema
    assert!(!is_subtyp_of(&db, &product_typ, &schema_typ));
  }

  // schema does not accept a product type as subtype of itself
  #[test]
  fn schema_typ_should_reject_product_as_subtype_of_schema() {
    let db = make_db();
    let schema_typ: TdTypEnum = TdSchemaTyp::new(
      &db,
      "Test".to_string(),
      BTreeMap::new(),
      make_property_descriptors(
        &db,
        BTreeMap::from([(
          IStr::new("name"),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        )]),
      ),
      BTreeMap::new(),
      None,
      None,
    )
    .into();
    let product_typ: TdTypEnum = TdProductTyp::new(
      &db,
      None,
      BTreeMap::from([(
        IStr::new("name"),
        LazyTyp::eager(get_string_typ(&db).get().into()),
      )]),
    )
    .into();
    // Schema -> product with matching fields is fine
    assert!(is_subtyp_of(&db, &schema_typ, &product_typ));
  }

  /* type rejection: concrete types reject wrong-kind supertypes */

  // null does not accept non-null types
  #[test]
  fn null_typ_should_reject_non_null() {
    let db = make_db();
    let null_typ: TdTypEnum = get_null_typ(&db).get().into();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &string_typ, &null_typ));
  }

  // list does not accept non-list types
  #[test]
  fn list_typ_should_reject_non_list() {
    let db = make_db();
    let list_string_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).get().into())])
      .value(&db)
      .typ
      .clone();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &string_typ, &list_string_typ));
  }

  // dict does not accept non-dict types
  #[test]
  fn dict_typ_should_reject_non_dict() {
    let db = make_db();
    let dict_typ: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(get_string_typ(&db).get().into()),
          LazyTyp::eager(get_string_typ(&db).get().into()),
        ],
      )
      .value(&db)
      .typ
      .clone();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &string_typ, &dict_typ));
  }

  /* is_type metatype checks */

  // primitive types are not metatypes
  #[test]
  fn builtin_typ_should_not_be_metatype() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    assert!(!string_typ.is_typ(&db), "string is not a metatype");
  }

  // type itself is a metatype
  #[test]
  fn typ_typ_should_be_metatype() {
    let db = make_db();
    let typ_typ: TdTypEnum = get_typ_typ(&db).get().into();
    assert!(typ_typ.is_typ(&db), "type is a metatype");
  }

  // schema_meta is a metatype (subtype of type)
  #[test]
  fn schema_meta_should_be_metatype() {
    let db = make_db();
    let schema: TdTypEnum = get_schema_meta_typ(&db).get().into();
    assert!(schema.is_typ(&db), "schema is a metatype (subtype of type)");
  }

  /* function type variance */

  // identical function signatures are subtypes of each other
  #[test]
  fn func_typ_should_accept_same_signature() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let func_typ = TdFuncTyp::get(&db, vec![string_typ.clone()], number_typ.clone());
    let func_typ2 = TdFuncTyp::get(&db, vec![string_typ], number_typ);
    let func_typ: TdTypEnum = func_typ.into();
    let func_typ2: TdTypEnum = func_typ2.into();
    assert!(is_subtyp_of(&db, &func_typ2, &func_typ));
  }

  // return type is covariant: narrower return is a subtype
  #[test]
  fn func_typ_should_accept_covariant_return() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let literal_typ: TdTypEnum = create_lit_string(&db, "hello");
    // fn(string) -> string should accept fn(string) -> literal "hello"
    let expected_typ = TdFuncTyp::get(&db, vec![string_typ.clone()], string_typ.clone());
    let actual_typ = TdFuncTyp::get(&db, vec![string_typ], literal_typ);
    let expected_typ: TdTypEnum = expected_typ.into();
    let actual_typ: TdTypEnum = actual_typ.into();
    assert!(is_subtyp_of(&db, &actual_typ, &expected_typ));
  }

  // wider return type is not a subtype
  #[test]
  fn func_typ_should_reject_wider_return() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    // fn() -> string should reject fn() -> number
    let expected_typ = TdFuncTyp::get(&db, vec![], string_typ);
    let actual_typ = TdFuncTyp::get(&db, vec![], number_typ);
    let expected_typ: TdTypEnum = expected_typ.into();
    let actual_typ: TdTypEnum = actual_typ.into();
    assert!(!is_subtyp_of(&db, &actual_typ, &expected_typ));
  }

  // parameter type is contravariant: wider param is a subtype
  #[test]
  fn func_typ_should_accept_contravariant_param() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let literal_typ: TdTypEnum = create_lit_string(&db, "hello");
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    // fn(literal "hello") -> number should accept fn(string) -> number
    // because string accepts literal "hello" (contravariant)
    let expected_typ = TdFuncTyp::get(&db, vec![literal_typ], number_typ.clone());
    let actual_typ = TdFuncTyp::get(&db, vec![string_typ], number_typ);
    let expected_typ: TdTypEnum = expected_typ.into();
    let actual_typ: TdTypEnum = actual_typ.into();
    assert!(is_subtyp_of(&db, &actual_typ, &expected_typ));
  }

  // narrower parameter type is not a subtype (contravariance)
  #[test]
  fn func_typ_should_reject_narrower_param() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let literal_typ: TdTypEnum = create_lit_string(&db, "hello");
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    // fn(string) -> number should reject fn(literal "hello") -> number
    // because literal "hello" does not accept string (too narrow)
    let expected_typ = TdFuncTyp::get(&db, vec![string_typ], number_typ.clone());
    let actual_typ = TdFuncTyp::get(&db, vec![literal_typ], number_typ);
    let expected_typ: TdTypEnum = expected_typ.into();
    let actual_typ: TdTypEnum = actual_typ.into();
    assert!(!is_subtyp_of(&db, &actual_typ, &expected_typ));
  }

  // different arity is not a subtype
  #[test]
  fn func_typ_should_reject_arity_mismatch() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let expected_typ = TdFuncTyp::get(&db, vec![string_typ.clone()], number_typ.clone());
    let actual_typ = TdFuncTyp::get(&db, vec![string_typ, number_typ.clone()], number_typ);
    let expected_typ: TdTypEnum = expected_typ.into();
    let actual_typ: TdTypEnum = actual_typ.into();
    assert!(!is_subtyp_of(&db, &actual_typ, &expected_typ));
  }

  /* type variable (free variable) subtyping */

  fn get_test_site(
    db: &TypedownDatabase,
    project: crate::db::types::Project,
    file: crate::db::types::File,
  ) -> crate::db::types::ProjectRedNode {
    crate::db::derived::parse_file::parse_file(db, project, file)
      .get()
      .value(db)
      .ast
      .clone()
  }

  // a free variable is only a subtype of itself, not of a different variable
  #[test]
  fn free_variable_should_only_be_subtype_of_itself() {
    let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
    let site = get_test_site(&db, project, file);
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let bound1 = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(string_typ),
      Variance::Covariant,
    );
    let variable1: TdTypEnum = TdFreeVariableTyp::new(&db, bound1, site.clone()).into();
    let bound2 = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      1,
      LazyTyp::eager(number_typ),
      Variance::Covariant,
    );
    let variable2: TdTypEnum = TdFreeVariableTyp::new(&db, bound2, site).into();
    assert!(is_subtyp_of(&db, &variable1, &variable1));
    assert!(!is_subtyp_of(&db, &variable1, &variable2));
  }

  // a free variable is a subtype of its upper bound but not of an unrelated type
  #[test]
  fn free_variable_should_be_subtype_of_its_upper_bound() {
    let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
    let site = get_test_site(&db, project, file);
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let bound = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(string_typ.clone()),
      Variance::Covariant,
    );
    let variable: TdTypEnum = TdFreeVariableTyp::new(&db, bound, site).into();
    assert!(is_subtyp_of(&db, &variable, &string_typ));
    assert!(!is_subtyp_of(&db, &variable, &number_typ));
  }

  // a concrete type is not a subtype of a free variable
  #[test]
  fn free_variable_should_not_accept_concrete_type_as_subtype() {
    let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
    let site = get_test_site(&db, project, file);
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let bound = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let variable: TdTypEnum = TdFreeVariableTyp::new(&db, bound, site).into();
    assert!(!is_subtyp_of(&db, &string_typ, &variable));
  }

  // a free variable with another variable as its upper bound is transitively bounded
  #[test]
  fn free_variable_should_propagate_bound_transitively() {
    let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
    let site = get_test_site(&db, project, file);
    let bound2 = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      1,
      LazyTyp::eager(get_obj_typ(&db).get().into()),
      Variance::Covariant,
    );
    let variable2: TdTypEnum = TdFreeVariableTyp::new(&db, bound2, site.clone()).into();
    let bound1 = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(variable2.clone()),
      Variance::Covariant,
    );
    let variable1: TdTypEnum = TdFreeVariableTyp::new(&db, bound1, site).into();

    assert!(is_subtyp_of(&db, &variable1, &variable2));
    assert!(!is_subtyp_of(&db, &variable2, &variable1));
  }

  // same bound at different instantiation sites produces distinct non-subtype variables
  #[test]
  fn free_variable_at_different_sites_should_not_be_subtypes_of_each_other() {
    let (db, project, _) = load_local_vault(file!(), "fixture", "valid_person.td");
    let files: Vec<_> = project.value(&db).files.clone().values().copied().collect();
    let site_a = get_test_site(&db, project, files[0]);
    let site_b = get_test_site(&db, project, files[1]);
    let upper_bound = LazyTyp::eager(get_obj_typ(&db).get().into());

    // Same index and upper bound, different instantiation sites
    let bound_a = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      upper_bound.clone(),
      Variance::Covariant,
    );
    let variable_a: TdTypEnum = TdFreeVariableTyp::new(&db, bound_a, site_a).into();
    let bound_b = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      upper_bound,
      Variance::Covariant,
    );
    let variable_b: TdTypEnum = TdFreeVariableTyp::new(&db, bound_b, site_b).into();

    // Without instantiation site, these would collide and be subtypes of each other
    assert!(is_subtyp_of(&db, &variable_a, &variable_a));
    assert!(!is_subtyp_of(&db, &variable_a, &variable_b));
    assert!(!is_subtyp_of(&db, &variable_b, &variable_a));
  }

  /* existential type subtyping */

  // a bare type that matches the existential body satisfies the existential
  #[test]
  fn existential_should_be_satisfied_by_matching_bare_type() {
    let db = make_db();
    let list_string_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).get().into())])
      .value(&db)
      .typ
      .clone();
    let existential_typ: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(&db, vec![], vec![]),
      Some(LazyTyp::eager(list_string_typ.clone())),
    )
    .into();

    // matches body directly
    // List[string] <= exists. List[string]
    assert!(is_subtyp_of(&db, &list_string_typ, &existential_typ));
  }

  // existential as subtype: delegates to bound variable upper bound
  #[test]
  fn existential_as_subtype_should_delegate_to_upper_bound() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let object_typ: TdTypEnum = get_obj_typ(&db).get().into();

    // exists T0 <: string. T0
    let bound_variable_0_string = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(string_typ.clone()),
      Variance::Covariant,
    );
    let existential_bound_typ: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(&db, vec![bound_variable_0_string], vec![]),
      Some(LazyTyp::eager(bound_variable_0_string.into())),
    )
    .into();

    // T0 delegates to upper bound string
    // exists T0 <: string. T0 <= string
    assert!(is_subtyp_of(&db, &existential_bound_typ, &string_typ));

    // exists T0 <: Object. List[T0]
    let bound_variable_0_obj = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(object_typ.clone()),
      Variance::Covariant,
    );
    let list_bound_typ: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(bound_variable_0_obj.into())])
      .value(&db)
      .typ
      .clone();
    let existential_list_typ: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(&db, vec![bound_variable_0_obj], vec![]),
      Some(LazyTyp::eager(list_bound_typ)),
    )
    .into();
    let list_obj: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(object_typ)])
      .value(&db)
      .typ
      .clone();
    let list_string: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(string_typ)])
      .value(&db)
      .typ
      .clone();

    // Object <= Object holds
    // exists T0 <: Object. List[T0] <= List[Object]
    assert!(is_subtyp_of(&db, &existential_list_typ, &list_obj));

    // upper bound Object <= string fails
    // exists T0 <: Object. List[T0] <= List[string]
    assert!(!is_subtyp_of(&db, &existential_list_typ, &list_string));
  }

  // witness solving must satisfy the declared bound across all positions
  #[test]
  fn existential_should_enforce_bound_on_solved_witness() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let object_typ: TdTypEnum = get_obj_typ(&db).get().into();

    let bound_variable_0_obj = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(object_typ.clone()),
      Variance::Covariant,
    );
    let variable: TdTypEnum = bound_variable_0_obj.into();

    let list_string: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(string_typ.clone())])
      .value(&db)
      .typ
      .clone();
    let list_variable: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(variable.clone())])
      .value(&db)
      .typ
      .clone();
    let existential_list_typ: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(&db, vec![bound_variable_0_obj], vec![]),
      Some(LazyTyp::eager(list_variable)),
    )
    .into();

    // solves witness T2 = string
    // List[string] <= exists T2 <: Object. List[T2]
    assert!(is_subtyp_of(&db, &list_string, &existential_list_typ));

    let bound_variable_0_num = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(number_typ.clone()),
      Variance::Covariant,
    );
    let variable_number_bound: TdTypEnum = bound_variable_0_num.into();
    let list_variable_number: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(variable_number_bound)])
      .value(&db)
      .typ
      .clone();
    let existential_list_number_bound: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(&db, vec![bound_variable_0_num], vec![]),
      Some(LazyTyp::eager(list_variable_number)),
    )
    .into();

    // witness string violates bound number
    // List[string] <= exists T2 <: number. List[T2]
    assert!(!is_subtyp_of(
      &db,
      &list_string,
      &existential_list_number_bound
    ));

    let func_string_string: TdTypEnum =
      TdFuncTyp::get(&db, vec![string_typ.clone()], string_typ.clone()).into();
    let bound_variable_0_obj2 = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(object_typ.clone()),
      Variance::Covariant,
    );
    let variable2: TdTypEnum = bound_variable_0_obj2.into();
    let func_variable_variable: TdTypEnum =
      TdFuncTyp::get(&db, vec![variable2.clone()], variable2.clone()).into();
    let existential_func: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(&db, vec![bound_variable_0_obj2], vec![]),
      Some(LazyTyp::eager(func_variable_variable)),
    )
    .into();

    // solves witness T2 = string across covariant & contravariant positions
    // func(string) -> string <= exists T2 <: Object. func(T2) -> T2
    assert!(is_subtyp_of(&db, &func_string_string, &existential_func));

    let func_number_string: TdTypEnum = TdFuncTyp::get(&db, vec![number_typ], string_typ).into();

    // lower bound string <= upper bound number is false
    // func(number) -> string <= exists T2 <: Object. func(T2) -> T2
    assert!(!is_subtyp_of(&db, &func_number_string, &existential_func));
  }

  // multi-parameter existentials solve each witness independently
  #[test]
  fn existential_should_solve_multiple_witnesses_independently() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let number_typ: TdTypEnum = get_number_typ(&db).get().into();
    let object_typ: TdTypEnum = get_obj_typ(&db).get().into();

    let bound_variable_0_obj = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(object_typ.clone()),
      Variance::Covariant,
    );
    let bound_variable_1_obj = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      1,
      LazyTyp::eager(object_typ.clone()),
      Variance::Covariant,
    );
    let variable1: TdTypEnum = bound_variable_0_obj.into();
    let variable2: TdTypEnum = bound_variable_1_obj.into();

    let dict_variable: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![LazyTyp::eager(variable1.clone()), LazyTyp::eager(variable2)],
      )
      .value(&db)
      .typ
      .clone();

    let existential_dict_typ: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(
        &db,
        vec![bound_variable_0_obj, bound_variable_1_obj],
        vec![],
      ),
      Some(LazyTyp::eager(dict_variable)),
    )
    .into();

    let dict_string_number: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![
          LazyTyp::eager(string_typ.clone()),
          LazyTyp::eager(number_typ.clone()),
        ],
      )
      .value(&db)
      .typ
      .clone();

    // solves T1 = string and T2 = number
    // Dict[string, number] <= exists T1 <: Object, T2 <: Object. Dict[T1, T2]
    assert!(is_subtyp_of(
      &db,
      &dict_string_number,
      &existential_dict_typ
    ));

    let bound_variable_0_obj2 = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(object_typ.clone()),
      Variance::Covariant,
    );
    let bound_variable_1_str = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      1,
      LazyTyp::eager(string_typ.clone()),
      Variance::Covariant,
    );
    let variable1b: TdTypEnum = bound_variable_0_obj2.into();
    let variable2_string: TdTypEnum = bound_variable_1_str.into();
    let dict_variable_string_bound: TdTypEnum = get_dict_typ(&db)
      .get()
      .instantiate(
        &db,
        vec![LazyTyp::eager(variable1b), LazyTyp::eager(variable2_string)],
      )
      .value(&db)
      .typ
      .clone();
    let existential_dict_string_bound: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(
        &db,
        vec![bound_variable_0_obj2, bound_variable_1_str],
        vec![],
      ),
      Some(LazyTyp::eager(dict_variable_string_bound)),
    )
    .into();

    // witness T2 = number violates bound string
    // Dict[string, number] <= exists T1 <: string, T2 <: string. Dict[T1, T2]
    assert!(!is_subtyp_of(
      &db,
      &dict_string_number,
      &existential_dict_string_bound
    ));
  }

  // existential is subtype of a wider existential when bound is narrower
  #[test]
  fn existential_should_be_subtype_of_existential_with_wider_bound() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let object_typ: TdTypEnum = get_obj_typ(&db).get().into();

    let bound_variable_0_str = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(string_typ.clone()),
      Variance::Covariant,
    );
    let variable_string: TdTypEnum = bound_variable_0_str.into();
    let list_variable_string: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(variable_string)])
      .value(&db)
      .typ
      .clone();

    let existential_string: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(&db, vec![bound_variable_0_str], vec![]),
      Some(LazyTyp::eager(list_variable_string)),
    )
    .into();

    let bound_variable_0_obj = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(object_typ.clone()),
      Variance::Covariant,
    );
    let variable_obj: TdTypEnum = bound_variable_0_obj.into();
    let list_variable_obj: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(variable_obj)])
      .value(&db)
      .typ
      .clone();
    let existential_obj: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(&db, vec![bound_variable_0_obj], vec![]),
      Some(LazyTyp::eager(list_variable_obj)),
    )
    .into();

    // bound subsumption string <= Object holds
    // (exists T1 <: string. List[T1]) <= (exists T2 <: Object. List[T2])
    assert!(is_subtyp_of(&db, &existential_string, &existential_obj));

    // bound Object <= string is false
    // (exists T2 <: Object. List[T2]) <= (exists T1 <: string. List[T1])
    assert!(!is_subtyp_of(&db, &existential_obj, &existential_string));
  }

  // bare type and existential interact correctly in both directions
  #[test]
  fn existential_should_interact_correctly_with_bare_type_in_both_directions() {
    let db = make_db();
    let string_typ: TdTypEnum = get_string_typ(&db).get().into();
    let object_typ: TdTypEnum = get_obj_typ(&db).get().into();

    let bound_variable_0_obj = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(object_typ.clone()),
      Variance::Covariant,
    );
    let variable_obj: TdTypEnum = bound_variable_0_obj.into();
    let list_variable_obj: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(variable_obj)])
      .value(&db)
      .typ
      .clone();
    let existential_obj: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(&db, vec![bound_variable_0_obj], vec![]),
      Some(LazyTyp::eager(list_variable_obj)),
    )
    .into();

    let list_string: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(string_typ.clone())])
      .value(&db)
      .typ
      .clone();

    // bare subtype solves witness T = string
    // List[string] <= exists T <: Object. List[T]
    assert!(is_subtyp_of(&db, &list_string, &existential_obj));

    let bound_variable_0_str = TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
      0,
      LazyTyp::eager(string_typ.clone()),
      Variance::Covariant,
    );
    let variable_string: TdTypEnum = bound_variable_0_str.into();
    let list_variable_string: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(variable_string)])
      .value(&db)
      .typ
      .clone();
    let existential_string: TdTypEnum = TdExistentialTyp::new(
      &db,
      TypParams::new(&db, vec![bound_variable_0_str], vec![]),
      Some(LazyTyp::eager(list_variable_string)),
    )
    .into();

    let list_obj: TdTypEnum = get_list_typ(&db)
      .get()
      .instantiate(&db, vec![LazyTyp::eager(object_typ)])
      .value(&db)
      .typ
      .clone();

    // existential subtype opens T with upper bound string <= Object
    // (exists T <: string. List[T]) <= List[Object]
    assert!(is_subtyp_of(&db, &existential_string, &list_obj));

    // witness Object violates bound string
    // List[Object] <= exists T <: string. List[T]
    assert!(!is_subtyp_of(&db, &list_obj, &existential_string));

    // open T bound Object <= string is false
    // (exists T <: Object. List[T]) <= List[string]
    assert!(!is_subtyp_of(&db, &existential_obj, &list_string));
  }

  /* lit<T> subtyping rules
  Rule 1: lit<A> <: lit<B> only if A == B
  Rule 2: lit<A> <: B iff A is an instance of B
  Rule 3: A <: lit<B> never (except identity or never) */

  fn create_lit_typ<'a>(db: &'a TypedownDatabase, typ: TdTypEnum<'a>) -> TdTypEnum<'a> {
    get_lit_typ(db, LitValue::Typ(typ)).get().into()
  }

  // rule 1: lit<A> <: lit<B> only if A == B

  // lit<T> is a subtype of itself
  #[test]
  fn lit_typ_should_be_subtype_of_itself() {
    let db = make_db();
    let lit_string = create_lit_typ(&db, get_string_typ(&db).get().into());
    assert!(is_subtyp_of(&db, &lit_string, &lit_string));
  }

  // lit<A> is not a subtype of lit<B> when A != B
  #[test]
  fn lit_typ_should_not_be_subtype_of_different_lit_typ() {
    let db = make_db();
    let lit_string = create_lit_typ(&db, get_string_typ(&db).get().into());
    let lit_number = create_lit_typ(&db, get_number_typ(&db).get().into());
    assert!(!is_subtyp_of(&db, &lit_string, &lit_number));
    assert!(!is_subtyp_of(&db, &lit_number, &lit_string));
  }

  // rule 2: lit<A> <: B iff A is an instance of B

  // lit<string_typ> is a subtype of type (string_typ's runtime type)
  #[test]
  fn lit_typ_should_be_subtype_of_its_runtime_type() {
    let db = make_db();
    // string_typ has type TdTypTyp, so lit<string> <: type
    let lit_string = create_lit_typ(&db, get_string_typ(&db).get().into());
    let typ_typ: TdTypEnum = get_typ_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &lit_string, &typ_typ));
  }

  // lit<T> is a subtype of obj (universal type)
  #[test]
  fn lit_typ_should_be_subtype_of_obj() {
    let db = make_db();
    let lit_string = create_lit_typ(&db, get_string_typ(&db).get().into());
    let obj: TdTypEnum = get_obj_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &lit_string, &obj));
  }

  // lit<T> is not a subtype of an unrelated type
  #[test]
  fn lit_typ_should_not_be_subtype_of_unrelated_type() {
    let db = make_db();
    let lit_string = create_lit_typ(&db, get_string_typ(&db).get().into());
    let number: TdTypEnum = get_number_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &lit_string, &number));
  }

  // lit<schema_meta> is a subtype of type since schema_meta's runtime type is type
  #[test]
  fn lit_schema_meta_should_be_subtype_of_typ_typ() {
    let db = make_db();
    // schema_meta has type TdTypTyp, so lit<schema_meta> <: type
    let lit_schema_meta = create_lit_typ(&db, get_schema_meta_typ(&db).get().into());
    let typ_typ: TdTypEnum = get_typ_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &lit_schema_meta, &typ_typ));
  }

  // rule 3: A <: lit<B> never (except identity and never)

  // type is not a subtype of lit<T>
  #[test]
  fn typ_typ_should_not_be_subtype_of_lit_typ() {
    let db = make_db();
    let lit_string = create_lit_typ(&db, get_string_typ(&db).get().into());
    let typ_typ: TdTypEnum = get_typ_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &typ_typ, &lit_string));
  }

  // obj is not a subtype of lit<T>
  #[test]
  fn obj_should_not_be_subtype_of_lit_typ() {
    let db = make_db();
    let lit_string = create_lit_typ(&db, get_string_typ(&db).get().into());
    let obj: TdTypEnum = get_obj_typ(&db).get().into();
    assert!(!is_subtyp_of(&db, &obj, &lit_string));
  }

  // never is a subtype of everything, including lit<T>
  #[test]
  fn never_should_be_subtype_of_lit_typ() {
    let db = make_db();
    let lit_string = create_lit_typ(&db, get_string_typ(&db).get().into());
    let never: TdTypEnum = get_never_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &never, &lit_string));
  }

  // lit<Schema> subtyping with real schemas

  // lit<Person> is a subtype of schema_meta since Person is a schema
  #[test]
  fn lit_schema_should_be_subtype_of_schema_meta() {
    let (db, project, file) = load_local_vault(file!(), "fixture", "_types/Person.td");
    let symbol = file_symbol(&db, project, file)
      .get()
      .value(&db)
      .value
      .unwrap();
    let person_typ = evaluate_typ(&db, symbol)
      .get()
      .value(&db)
      .typ
      .clone()
      .unwrap();

    let lit_person = create_lit_typ(&db, person_typ);
    let schema_meta: TdTypEnum = get_schema_meta_typ(&db).get().into();

    assert!(is_subtyp_of(&db, &lit_person, &schema_meta));
  }

  // lit<Person> and lit<Student> are not subtypes of each other even if Student extends Person
  #[test]
  fn lit_schema_should_not_be_subtype_of_different_lit_schema() {
    let (db, project, _) = load_local_vault(file!(), "fixture", "_types/Person.td");

    let person_file = *project
      .value(&db)
      .files
      .clone()
      .iter()
      .find(|(path, _)| path.ends_with("_types/Person.td"))
      .unwrap()
      .1;
    let student_file = *project
      .value(&db)
      .files
      .clone()
      .iter()
      .find(|(path, _)| path.ends_with("_types/Student.td"))
      .unwrap()
      .1;

    let person_symbol = file_symbol(&db, project, person_file)
      .get()
      .value(&db)
      .value
      .unwrap();
    let student_symbol = file_symbol(&db, project, student_file)
      .get()
      .value(&db)
      .value
      .unwrap();
    let person_typ = evaluate_typ(&db, person_symbol)
      .get()
      .value(&db)
      .typ
      .clone()
      .unwrap();
    let student_typ = evaluate_typ(&db, student_symbol)
      .get()
      .value(&db)
      .typ
      .clone()
      .unwrap();

    let lit_person = create_lit_typ(&db, person_typ);
    let lit_student = create_lit_typ(&db, student_typ);

    // lit<Person> != lit<Student> even though Student extends Person
    assert!(!is_subtyp_of(&db, &lit_person, &lit_student));
    assert!(!is_subtyp_of(&db, &lit_student, &lit_person));

    // but both are subtypes of schema_meta
    let schema_meta: TdTypEnum = get_schema_meta_typ(&db).get().into();
    assert!(is_subtyp_of(&db, &lit_person, &schema_meta));
    assert!(is_subtyp_of(&db, &lit_student, &schema_meta));
  }
}
