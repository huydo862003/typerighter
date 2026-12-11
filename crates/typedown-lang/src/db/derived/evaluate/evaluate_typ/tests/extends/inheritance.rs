use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_evaluate_typ;
use crate::tests::utils::fixture::load_vault_fixture;

use super::super::utils::render_subtype_relation;

/* field inheritance */
// a child schema inherits all parent fields and also exposes its own fields
#[test]
fn extends_should_inherit_parent_fields() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Student.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema Student
  parent: Person
  fields:
    age: number
    name: string
    student_id: string
diagnostics: []"#
  );
}

// a child schema has its parent typ set to the declared parent schema
#[test]
fn extends_should_set_parent_typ_to_declared_schema() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Student.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema Student
  parent: Person
  fields:
    age: number
    name: string
    student_id: string
diagnostics: []"#
  );
}

/* subtype relationship */
// a child schema is a subtype of its parent but the parent is not a subtype of the child
#[test]
fn extends_should_make_child_subtyp_of_parent() {
  let output = render_subtype_relation("evaluate/my_vault", "_types/Student.td", "Person.td");
  assert_eq!(
    output,
    r#"Student <: Person = true
Person <: Student = false"#
  );
}
