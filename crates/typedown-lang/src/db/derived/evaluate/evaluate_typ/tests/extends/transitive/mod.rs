use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

use crate::tests::utils::typecheck::render_subtype_relation;

/* transitive inheritance */
// a grandchild schema inherits fields from all ancestors in the chain
#[test]
fn extends_transitive_chain_should_inherit_all_ancestor_fields() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/GradStudent.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: GradStudent
diagnostics: (none)"#
  );
}

// a grandchild schema is a subtype of the root ancestor via nominal subtyping
#[test]
fn extends_transitive_chain_should_be_subtyp_of_root_ancestor() {
  let output = render_subtype_relation(file!(), "fixture", "_types/GradStudent.td", "Person.td");
  assert_eq!(
    output,
    r#"GradStudent <: Person = true
Person <: GradStudent = false"#
  );
}

/* no-properties child */
// a child schema with _extends but no properties block inherits all parent fields
#[test]
fn extends_with_no_own_properties_should_inherit_all_parent_fields() {
  // A schema with _extends but no properties block still inherits all parent fields
  let (db, project, file) = load_local_vault(
    file!(),
    "../fixtures/extends_vault",
    "_types/NoPropsChild.td",
  );
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: NoPropsChild
diagnostics: (none)"#
  );
}

/* self-referential override */
// a subtype that overrides a field with a self-referential type does not cause a query cycle
#[test]
fn extends_with_self_referential_field_override_should_not_panic() {
  let (db, project, file) = load_local_vault(
    file!(),
    "../fixtures/computed_self_ref_cycle",
    "_types/PltBook.td",
  );
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: PltBook
diagnostics: (none)"#
  );
}
