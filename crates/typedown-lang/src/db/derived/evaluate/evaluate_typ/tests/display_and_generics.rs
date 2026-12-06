use super::helpers::make_db;
use crate::db::types::typecheck::validate_typ_params;
use crate::db::types::{
  Binder, BuiltinSchemaKind, LazyTyp, LitValue, TdBoundVariableTyp, TdProductTyp, TdStaticTyp,
  TdTypEnum, TypParams, Variance,
};
use crate::db::{
  derived::evaluate::evaluate_typ::evaluate_typ,
  derived::get_builtin_typs::{
    get_bool_typ, get_date_typ, get_datetime_typ, get_dict_typ, get_list_typ, get_lit_typ,
    get_never_typ, get_null_typ, get_number_typ, get_schema_meta_typ, get_string_typ, get_sum_typ,
    get_time_typ, get_typ_typ,
  },
  derived::name_resolver::file_symbol::file_symbol,
  fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;
use std::collections::BTreeMap;

#[test]
fn display_name_builtin_types() {
  let db = make_db();
  let get_display_name = |typ: TdTypEnum<'_>| typ.display_name(&db);
  assert_eq!(get_display_name(get_string_typ(&db).into()), "string");
  assert_eq!(get_display_name(get_number_typ(&db).into()), "number");
  assert_eq!(get_display_name(get_bool_typ(&db).into()), "boolean");
  assert_eq!(get_display_name(get_date_typ(&db).into()), "date");
  assert_eq!(get_display_name(get_datetime_typ(&db).into()), "datetime");
  assert_eq!(get_display_name(get_time_typ(&db).into()), "time");
  assert_eq!(get_display_name(get_list_typ(&db).into()), "list");
  assert_eq!(get_display_name(get_dict_typ(&db).into()), "dict");
  assert_eq!(get_display_name(get_typ_typ(&db).into()), "type");
  assert_eq!(get_display_name(get_schema_meta_typ(&db).into()), "schema");
  assert_eq!(get_display_name(get_never_typ(&db).into()), "never");
  assert_eq!(get_display_name(get_null_typ(&db).into()), "null");
}

#[test]
fn display_name_literal_types() {
  let db = make_db();
  let get_display_name = |typ: TdTypEnum<'_>| typ.display_name(&db);
  assert_eq!(
    get_display_name(get_lit_typ(&db, LitValue::String("draft".to_string())).into()),
    r#""draft""#
  );
  assert_eq!(
    get_display_name(get_lit_typ(&db, LitValue::Number("42".to_string())).into()),
    "42"
  );
  assert_eq!(
    get_display_name(get_lit_typ(&db, LitValue::Bool(true)).into()),
    "true"
  );
}

#[test]
fn display_name_sum_typ() {
  let db = make_db();
  let sum_typ = get_sum_typ(
    &db,
    vec![
      LazyTyp::eager(get_string_typ(&db).into()),
      LazyTyp::eager(get_number_typ(&db).into()),
    ],
  );
  let sum_typ: TdTypEnum = sum_typ.into();
  assert_eq!(sum_typ.display_name(&db), "string | number");
}

#[test]
fn display_name_product_typ() {
  let db = make_db();
  let product_typ = TdProductTyp::new(
    &db,
    None,
    BTreeMap::from([(
      "name".to_string(),
      LazyTyp::eager(get_string_typ(&db).into()),
    )]),
  );
  let product_typ: TdTypEnum = product_typ.into();
  assert_eq!(product_typ.display_name(&db), "{ name: string }");
}

#[test]
fn display_name_instantiated_list() {
  let db = make_db();
  let list_string_typ = TdTypEnum::from(get_list_typ(&db))
    .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).into())]);
  assert_eq!(list_string_typ.typ(&db).display_name(&db), "list[string]");
}

#[test]
fn display_name_instantiated_dict() {
  let db = make_db();
  let dict_string_number = TdTypEnum::from(get_dict_typ(&db)).instantiate(
    &db,
    vec![
      LazyTyp::eager(get_string_typ(&db).into()),
      LazyTyp::eager(get_number_typ(&db).into()),
    ],
  );
  assert_eq!(
    dict_string_number.typ(&db).display_name(&db),
    "dict[string, number]"
  );
}

#[test]
fn evaluate_typ_instantiate_bounded_typ_violating_bound_produces_diagnostic() {
  let db = make_db();
  let number_typ = TdTypEnum::from(get_number_typ(&db));
  let string_typ = TdTypEnum::from(get_string_typ(&db));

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
    "expected TypeArgBoundViolation diagnostic in evaluate_typ"
  );
}

#[test]
fn display_name_user_defined_schema() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Person.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let typ = evaluate_typ(&db, symbol).typ(&db).unwrap();
  assert_eq!(typ.display_name(&db), "Person");
}

#[test]
fn display_name_anonymous_product() {
  let db = make_db();
  let product = TdProductTyp::new(
    &db,
    None,
    BTreeMap::from([(
      "name".to_string(),
      LazyTyp::eager(get_string_typ(&db).into()),
    )]),
  );
  let product_typ: TdTypEnum = product.into();
  assert_eq!(product_typ.display_name(&db), "{ name: string }");
}
