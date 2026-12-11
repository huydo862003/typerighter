use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_evaluate_typ;
use crate::tests::utils::fixture::load_vault_fixture;

/* user-defined schema display */
// a user-defined schema typ displays its declared name
#[test]
fn user_defined_schema_should_display_declared_name() {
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
