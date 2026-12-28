use crate::db::derived::get_builtin_typs::{
  get_bool_typ, get_config_typ, get_dict_typ, get_list_typ, get_number_typ, get_string_typ,
  get_sum_typ,
};
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::typecheck::is_nullable;
use crate::db::types::typecheck::validate_typ_params;
use crate::db::types::{
  Binder, BuiltinSchemaKind, LazyTyp, TdBoundVariableTyp, TdTypEnum, TypParams, Variance,
};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::syntax::diagnostic::*;
use typedown_types::istr::IStr;

fn make_db() -> TypedownDatabase {
  TypedownDatabase {
    storage: QueryStorage::default(),
  }
}

/* instantiate */

#[test]
fn instantiate_list_with_correct_arity() {
  let db = make_db();
  let list_typ = TdTypEnum::from(get_list_typ(&db).get());
  let string_typ = TdTypEnum::from(get_string_typ(&db).get());

  let result_typ = list_typ.instantiate(&db, vec![LazyTyp::eager(string_typ.clone())]);

  assert!(
    result_typ.value(&db).diagnostics.clone().is_empty(),
    "expected no diagnostics"
  );
  let instantiated = &result_typ.value(&db).typ;
  assert!(
    instantiated.arity(&db) == 0,
    "instantiated list should have arity 0"
  );
}

#[test]
fn instantiate_record_with_correct_arity() {
  let db = make_db();
  let record_typ = TdTypEnum::from(get_dict_typ(&db).get());
  let string_typ = TdTypEnum::from(get_string_typ(&db).get());
  let number_typ = TdTypEnum::from(get_number_typ(&db).get());

  let result_typ = record_typ.instantiate(
    &db,
    vec![LazyTyp::eager(string_typ), LazyTyp::eager(number_typ)],
  );

  assert!(
    result_typ.value(&db).diagnostics.is_empty(),
    "expected no diagnostics"
  );
  assert!(
    result_typ.value(&db).typ.arity(&db) == 0,
    "instantiated record should have arity 0"
  );
}

#[test]
fn instantiate_list_wrong_arity_produces_diagnostic() {
  let db = make_db();
  let list_typ = TdTypEnum::from(get_list_typ(&db).get());

  let result_typ = list_typ.instantiate(&db, vec![]);

  let diagnostics = &result_typ.value(&db).diagnostics;
  assert_eq!(diagnostics.len(), 1);
  assert!(
    matches!(
      diagnostics[0],
      TdDiagnostic {
        kind: TdDiagnosticKind::WrongTypArgCount {
          expected: 1,
          got: 0
        },
        ..
      }
    ),
    "expected WrongTypeArgCount diagnostic"
  );
}

#[test]
fn instantiate_record_wrong_arity_produces_diagnostic() {
  let db = make_db();
  let record_typ = TdTypEnum::from(get_dict_typ(&db).get());
  let string_typ = TdTypEnum::from(get_string_typ(&db).get());

  // Only 1 arg, record needs 2
  let result_typ = record_typ.instantiate(&db, vec![LazyTyp::eager(string_typ)]);

  let diagnostics = &result_typ.value(&db).diagnostics;
  assert_eq!(diagnostics.len(), 1);
  assert!(
    matches!(
      diagnostics[0],
      TdDiagnostic {
        kind: TdDiagnosticKind::WrongTypArgCount {
          expected: 2,
          got: 1
        },
        ..
      }
    ),
    "expected WrongTypeArgCount diagnostic"
  );
}

#[test]
fn instantiate_arity0_typ_with_no_args() {
  let db = make_db();
  let string_typ = TdTypEnum::from(get_string_typ(&db).get());
  let expected_typ = string_typ.clone();

  let result = string_typ.instantiate(&db, vec![]);

  assert!(
    result.value(&db).diagnostics.is_empty(),
    "expected no diagnostics"
  );
  assert!(
    result.value(&db).typ.clone() == expected_typ,
    "arity-0 type instantiated with no args should return itself"
  );
}

#[test]
fn instantiate_arity0_typ_with_extra_args_produces_diagnostic() {
  let db = make_db();
  let string_typ = TdTypEnum::from(get_string_typ(&db).get());
  let number_typ = TdTypEnum::from(get_number_typ(&db).get());

  let result = string_typ.instantiate(&db, vec![LazyTyp::eager(number_typ)]);

  let diagnostics = &result.value(&db).diagnostics;
  assert_eq!(diagnostics.len(), 1);
  assert!(
    matches!(
      diagnostics[0],
      TdDiagnostic {
        kind: TdDiagnosticKind::WrongTypArgCount {
          expected: 0,
          got: 1
        },
        ..
      }
    ),
    "expected WrongTypeArgCount diagnostic"
  );
}

#[test]
fn instantiate_bounded_typ_violating_bound_produces_diagnostic() {
  let db = make_db();
  let number_typ = TdTypEnum::from(get_number_typ(&db).get());
  let string_typ = TdTypEnum::from(get_string_typ(&db).get());

  let params = TypParams::new(
    &db,
    vec![TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(number_typ),
      Variance::Covariant,
    )],
    vec![],
  );
  let diagnostics = validate_typ_params(&db, Some(&params), &[LazyTyp::eager(string_typ)]);
  assert_eq!(diagnostics.len(), 1);
  assert!(
    matches!(
      diagnostics[0],
      TdDiagnostic {
        kind: TdDiagnosticKind::TypArgBoundViolation { .. },
        ..
      }
    ),
    "expected TypeArgBoundViolation diagnostic"
  );
}

/* sum_typ */

#[test]
fn sum_typ_flattening() {
  let db = make_db();
  let string_typ = LazyTyp::eager(get_string_typ(&db).get().into());
  let number_typ = LazyTyp::eager(get_number_typ(&db).get().into());
  let bool_typ = LazyTyp::eager(get_bool_typ(&db).get().into());

  let inner_sum_typ = get_sum_typ(&db, vec![number_typ.clone(), bool_typ.clone()]).get();
  let outer_sum_typ = get_sum_typ(
    &db,
    vec![string_typ.clone(), LazyTyp::eager(inner_sum_typ.into())],
  )
  .get();

  let members = &outer_sum_typ.value(&db).members;
  assert_eq!(members.len(), 3);
  assert!(members.contains(&string_typ));
  assert!(members.contains(&number_typ));
  assert!(members.contains(&bool_typ));
}

/* config_typ */

#[test]
fn config_typ_has_expected_fields() {
  let db = make_db();
  let config = get_config_typ(&db).get();
  let fields = &config.value(&db).fields;

  assert!(
    fields.contains_key(&IStr::new("version")),
    "missing version"
  );
  assert!(fields.contains_key(&IStr::new("vault")), "missing vault");
  assert!(fields.contains_key(&IStr::new("repo")), "missing repo");
  assert!(fields.contains_key(&IStr::new("theme")), "missing theme");
  assert!(fields.contains_key(&IStr::new("site")), "missing site");
  assert_eq!(fields.len(), 5, "unexpected field count");
}

#[test]
fn config_version_is_required() {
  let db = make_db();
  let config_typ = get_config_typ(&db).get();
  let fields = &config_typ.value(&db).fields;

  let version_typ = fields[&IStr::new("version")].resolve(&db).unwrap();
  assert!(
    !is_nullable(&db, &version_typ),
    "version should not be nullable"
  );
}

#[test]
fn config_site_has_expected_fields() {
  let db = make_db();
  let config = get_config_typ(&db).get();
  let fields = &config.value(&db).fields;

  let site_typ = fields[&IStr::new("site")].resolve(&db).unwrap();
  // site is nullable, unwrap the sum to get the product
  let site_product = if let TdTypEnum::TdSumTyp(sum) = &site_typ {
    sum
      .value(&db)
      .members
      .iter()
      .find_map(|member| {
        let resolved = member.resolve(&db)?;
        resolved.as_td_product_typ().cloned()
      })
      .expect("site sum should contain a product type")
  } else {
    panic!("site should be a sum type (nullable)")
  };

  let site_fields = &site_product.value(&db).fields;
  assert!(
    site_fields.contains_key(&IStr::new("title")),
    "missing title"
  );
  assert!(
    site_fields.contains_key(&IStr::new("description")),
    "missing description"
  );
  assert!(
    site_fields.contains_key(&IStr::new("base_path")),
    "missing base_path"
  );
  assert!(
    site_fields.contains_key(&IStr::new("author")),
    "missing author"
  );
  assert!(
    site_fields.contains_key(&IStr::new("license")),
    "missing license"
  );
  assert!(
    site_fields.contains_key(&IStr::new("public_dir")),
    "missing public_dir"
  );
  assert!(site_fields.contains_key(&IStr::new("nav")), "missing nav");
}
