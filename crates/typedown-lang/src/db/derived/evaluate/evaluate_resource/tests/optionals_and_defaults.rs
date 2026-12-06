use crate::db::types::TdRuntimeObj;
use crate::db::{
  derived::evaluate::evaluate_resource::evaluate_resource,
  derived::name_resolver::file_symbol::file_symbol, derived::parse_file::parse_file,
  derived::typechecker::typecheck::typecheck, fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;

// null evaluates to TdNullObj
#[test]
fn null_evaluates_to_null_obj() {
  let (db, project, file) = load_vault_fixture("evaluate/null_type", "null_value.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let result = obj
    .get_owned_field(&db, "result")
    .expect("should have result");
  assert!(
    result.as_td_null_obj().is_some(),
    "null should evaluate to TdNullObj"
  );
}

// string? field accepts null
#[test]
fn optional_field_accepts_null() {
  let (db, project, file) = load_vault_fixture("evaluate/null_type", "with_null.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let name = obj.get_owned_field(&db, "name").expect("should have name");
  assert_eq!(name.as_td_string_obj().unwrap().value(&db), "Alice");
  let nickname = obj
    .get_owned_field(&db, "nickname")
    .expect("should have nickname");
  assert!(
    nickname.as_td_null_obj().is_some(),
    "null value should be TdNullObj"
  );
}

// string? field accepts a string value
#[test]
fn optional_field_accepts_value() {
  let (db, project, file) = load_vault_fixture("evaluate/null_type", "with_value.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let nickname = obj
    .get_owned_field(&db, "nickname")
    .expect("should have nickname");
  let string_obj = nickname.as_td_string_obj().expect("should be a string");
  assert_eq!(string_obj.value(&db), "Bobby");
}

// string? field can be omitted
#[test]
fn optional_field_can_be_omitted() {
  let (db, project, file) = load_vault_fixture("evaluate/null_type", "without_optional.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_resource(&db, symbol);
  assert!(
    result.value(&db).is_some(),
    "resource with omitted optional field should evaluate"
  );
}

// string? field with wrong type produces typecheck error
#[test]
fn optional_field_wrong_typ_has_diagnostics() {
  let (db, project, file) = load_vault_fixture("evaluate/null_type", "wrong_type.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    !result.diagnostics(&db).is_empty(),
    "number in string? field should produce diagnostics"
  );
}

// _type: Schema? should produce a diagnostic
#[test]
fn nullable_typ_ref_has_diagnostics() {
  let (db, project, file) = load_vault_fixture("evaluate/null_type", "nullable_type_ref.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  let diagnostics = result.diagnostics(&db);
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnresolvedSchema { .. },
        ..
      }
    )),
    "_type: Schema? should produce UnresolvedSchema: {:?}",
    diagnostics
  );
}

// Missing a required field (name: string) produces MissingRequiredField diagnostic
#[test]
fn missing_required_field_has_diagnostics() {
  let (db, project, file) = load_vault_fixture("evaluate/null_type", "missing_required.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  let diagnostics = result.diagnostics(&db);
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::MissingRequiredField { field, ..}, .. } if field == "name")),
    "missing required field 'name' should produce diagnostic: {:?}",
    diagnostics
  );
}

// Missing a nullable field (nickname: string?) does NOT produce a diagnostic
#[test]
fn missing_nullable_field_no_diagnostics() {
  let (db, project, file) = load_vault_fixture("evaluate/null_type", "without_optional.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  let diagnostics = result.diagnostics(&db);
  assert!(
    !diagnostics.iter().any(
      |diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::MissingRequiredField { field, ..}, .. } if field == "nickname")
    ),
    "missing nullable field should not produce diagnostic: {:?}",
    diagnostics
  );
}

// Missing field on a product object evaluates to null at runtime
#[test]
fn missing_field_evaluates_to_null() {
  let (db, project, file) = load_vault_fixture("evaluate/null_type", "without_optional.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let nickname = obj
    .get_owned_field(&db, "nickname")
    .expect("missing field should return null, not None");
  assert!(
    nickname.as_td_null_obj().is_some(),
    "missing field should evaluate to TdNullObj"
  );
}

// Missing a field with a default value does NOT produce a MissingRequiredField diagnostic
#[test]
fn missing_field_with_default_no_diagnostics() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "default_resource.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  let diagnostics = result.diagnostics(&db);
  assert!(
    diagnostics.is_empty(),
    "missing field with default should not produce diagnostics: {:?}",
    diagnostics
  );
}

// Missing field with a default value evaluates to default_value at runtime
#[test]
fn missing_field_evaluates_to_default_value() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "default_resource.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let status_obj = obj
    .get_owned_field(&db, "status")
    .expect("field with default should return evaluated default object");
  let status_string = status_obj
    .as_td_string_obj()
    .expect("expected TdStrObj for status default");
  assert_eq!(status_string.value(&db), "draft");

  let count_obj = obj
    .get_owned_field(&db, "count")
    .expect("field with default should return evaluated default object");
  let count_number = count_obj
    .as_td_number_obj()
    .expect("expected TdNumberObj for count default");
  assert_eq!(count_number.value(&db), 0.0);
}
