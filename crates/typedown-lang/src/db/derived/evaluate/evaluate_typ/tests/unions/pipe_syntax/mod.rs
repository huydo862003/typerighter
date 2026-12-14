use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

/* pipe-syntax union variants */
// pipe-syntax enum fields resolve to correct sum types with optional flattening
#[test]
fn pipe_enum_schema_should_resolve_all_field_variants() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/WithPipeEnum.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: WithPipeEnum
diagnostics: (none)"#
  );
}
