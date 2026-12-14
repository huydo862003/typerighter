use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

use crate::tests::utils::typecheck::render_subtype_relation;

/* field inheritance */
// a child schema inherits all parent fields and also exposes its own fields
#[test]
fn extends_should_inherit_parent_fields() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/Student.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: Student
diagnostics: (none)"#
  );
}

// a child schema has its parent typ set to the declared parent schema
#[test]
fn extends_should_set_parent_typ_to_declared_schema() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/Student.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: Student
diagnostics: (none)"#
  );
}

/* subtype relationship */
// a child schema is a subtype of its parent but the parent is not a subtype of the child
#[test]
fn extends_should_make_child_subtyp_of_parent() {
  let output = render_subtype_relation(file!(), "fixture", "_types/Student.td", "Person.td");
  assert_eq!(
    output,
    r#"Student <: Person = true
Person <: Student = false"#
  );
}
