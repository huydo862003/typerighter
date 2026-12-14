use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

/* schema default validation */
// a schema with a correctly typed default field has no diagnostics
#[test]
fn schema_with_valid_default_should_have_no_diagnostics() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/DefaultValid.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: DefaultValid
diagnostics: (none)"#
  );
}

// default type validation is handled by the typecheck query, not evaluate_typ
#[test]
fn schema_with_mismatched_default_should_defer_validation_to_typecheck() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/DefaultInvalid.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: DefaultInvalid
diagnostics: (none)"#
  );
}
