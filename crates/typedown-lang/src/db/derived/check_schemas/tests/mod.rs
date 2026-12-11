use crate::db::derived::check_schemas::check_schemas;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::syntax::diagnostic::*;
use crate::tests::utils::fixture::{load_vault_fixture, load_vault_fixture_at};

/* valid schemas */

#[test]
// nested schemas with unique names pass check_schemas
fn check_schemas_should_allow_nested_schemas_with_unique_names() {
  let (db, project, _) = load_vault_fixture("evaluate/my_vault", "_types/Person.td");
  let result = check_schemas(&db, project);
  assert!(result.value(&db).diagnostics.clone().is_empty());
}

#[test]
// nested schema resolves to the correct schema type after evaluation
fn evaluate_resource_should_resolve_nested_schema_correctly() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_nested_schema.td");
  let symbol = file_symbol(&db, project, file).value(&db).value.unwrap();
  let result = evaluate_resource(&db, symbol);
  let value = result
    .value(&db)
    .value
    .clone()
    .expect("should evaluate to a value");
  let schema_obj = value.as_td_schema_obj().expect("should be a schema object");
  assert_eq!(
    schema_obj.value(&db).schema.display_name(&db),
    "SpecialPerson"
  );
}

/* duplicate schemas */

#[test]
// duplicate schema name across vault emits DuplicateSchemaName diagnostic
fn check_schemas_should_detect_duplicate_schema_names() {
  let (db, project, _) = load_vault_fixture_at(
    "src/db/derived/check_schemas/tests/fixtures/duplicate_schema_vault",
    "_types/Item.td",
  );
  let result = check_schemas(&db, project);
  let diagnostics = result.value(&db).diagnostics.clone();
  assert_eq!(diagnostics.len(), 1);
  assert!(matches!(
    &diagnostics[0],
    TdDiagnostic { kind: TdDiagnosticKind::DuplicateSchemaName { name, path, duplicate_of }, .. }
      if name == "Item" && path == "_types/nested/Item.td" && duplicate_of == "_types/Item.td"
  ));
}
