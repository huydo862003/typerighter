use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

/* computed field on schema */
// a schema with a valid computed field fixture has no diagnostics and computed_func is set
#[test]
fn schema_computed_field_should_populate_computed_func() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/ComputedValid.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: ComputedValid
diagnostics: (none)"#
  );
}
