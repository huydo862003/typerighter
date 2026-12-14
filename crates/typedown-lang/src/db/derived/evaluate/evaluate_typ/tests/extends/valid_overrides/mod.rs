use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

/* valid override and narrowing */
// overriding an inherited field's default value is a valid refinement
#[test]
fn extends_with_overridden_default_should_have_no_diagnostics() {
  let (db, project, file) = load_local_vault(
    file!(),
    "../fixtures/extends_vault",
    "_types/NarrowChild.td",
  );
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: NarrowChild
diagnostics: (none)"#
  );
}

// redefining an inherited field with the same type is a valid redundant override
#[test]
fn extends_with_identical_field_typ_should_have_no_diagnostics() {
  // Redefining an inherited field with the same type is silently allowed
  let (db, project, file) = load_local_vault(
    file!(),
    "../fixtures/extends_vault",
    "_types/RedundantChild.td",
  );
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: RedundantChild
diagnostics: (none)"#
  );
}

// narrowing a string field to a string literal is a valid refinement
#[test]
fn extends_with_literal_narrowing_should_have_no_diagnostics() {
  let (db, project, file) = load_local_vault(
    file!(),
    "../fixtures/extends_vault",
    "_types/LiteralNarrowChild.td",
  );
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: LiteralNarrowChild
diagnostics: (none)"#
  );
}

// narrowing an inherited field to a subschema type is a valid refinement
#[test]
fn extends_with_subschema_field_narrowing_should_have_no_diagnostics() {
  // EntityChild narrows its inherited `entity: Base` field to `entity: Extended`
  // Extended _extends Base so this is a valid refinement
  let (db, project, file) = load_local_vault(
    file!(),
    "../fixtures/extends_vault",
    "_types/EntityChild.td",
  );
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: EntityChild
diagnostics: (none)"#
  );
}
