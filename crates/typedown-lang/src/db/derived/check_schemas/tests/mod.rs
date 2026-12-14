use crate::db::derived::check_schemas::check_schemas;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::syntax::diagnostic::*;
use crate::tests::utils::fixture::load_local_vault;

/* valid schemas */

#[test]
// nested schemas with unique names pass check_schemas
fn check_schemas_should_allow_nested_schemas_with_unique_names() {
  let (db, project, _) = load_local_vault(file!(), "my_vault", "_types/Person.td");
  let result = check_schemas(&db, project).get();
  assert!(result.value(&db).diagnostics.is_empty());
}

#[test]
// nested schema resolves to the correct schema type after evaluation
fn evaluate_resource_should_resolve_nested_schema_correctly() {
  let (db, project, file) = load_local_vault(file!(), "my_vault", "valid_nested_schema.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .unwrap();
  let result = evaluate_resource(&db, symbol).get();
  let value = &result
    .value(&db)
    .value
    .as_ref()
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
  let (db, project, _) =
    load_local_vault(file!(), "fixtures/duplicate_schema_vault", "_types/Item.td");
  let result = check_schemas(&db, project).get();
  let diagnostics = &result.value(&db).diagnostics;
  assert_eq!(diagnostics.len(), 1);
  assert!(matches!(
    &diagnostics[0],
    TdDiagnostic { kind: TdDiagnosticKind::DuplicateSchemaName { name, path, duplicate_of }, .. }
      if name == "Item" && path == "_types/nested/Item.td" && duplicate_of == "_types/Item.td"
  ));
}
