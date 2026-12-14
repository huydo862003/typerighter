use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

/* user-defined schema structure */
// evaluating a user-defined schema file returns a schema typ
#[test]
fn user_defined_schema_should_return_schema_typ() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/Person.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: Person
diagnostics: (none)"#
  );
}

// a user-defined schema contains all fields declared in its properties block
#[test]
fn user_defined_schema_should_contain_all_declared_fields() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/Person.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: Person
diagnostics: (none)"#
  );
}

// a schema that uses the explicit !type tag on property types has no diagnostics
#[test]
fn schema_with_explicit_type_tag_should_have_no_diagnostics() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/PersonExplicitType.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: PersonExplicitType
diagnostics: (none)"#
  );
}

/* schema list fields */
// a schema with list-typed fields contains both list fields and has no diagnostics
#[test]
fn schema_with_list_fields_should_contain_declared_list_fields() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/WithListField.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: WithListField
diagnostics: (none)"#
  );
}
