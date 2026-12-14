use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

/* user-defined schema display */
// a user-defined schema typ displays its declared name
#[test]
fn user_defined_schema_should_display_declared_name() {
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
