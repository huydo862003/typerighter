use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_evaluate_typ;
use crate::tests::utils::fixture::load_vault_fixture;

/* user-defined schema structure */
// evaluating a user-defined schema file returns a schema typ
#[test]
fn user_defined_schema_should_return_schema_typ() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Person.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema Person
  parent: Object
  fields:
    age: number
    name: string
diagnostics: []"#
  );
}

// a user-defined schema contains all fields declared in its properties block
#[test]
fn user_defined_schema_should_contain_all_declared_fields() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Person.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema Person
  parent: Object
  fields:
    age: number
    name: string
diagnostics: []"#
  );
}

// a schema that uses the explicit !type tag on property types has no diagnostics
#[test]
fn schema_with_explicit_type_tag_should_have_no_diagnostics() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/PersonExplicitType.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema PersonExplicitType
  parent: Object
  fields:
    age: number
    name: string
diagnostics: []"#
  );
}

/* schema list fields */
// a schema with list-typed fields contains both list fields and has no diagnostics
#[test]
fn schema_with_list_fields_should_contain_declared_list_fields() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/WithListField.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema WithListField
  parent: Object
  fields:
    scores: list[number]
    tags: list[string]
diagnostics: []"#
  );
}
