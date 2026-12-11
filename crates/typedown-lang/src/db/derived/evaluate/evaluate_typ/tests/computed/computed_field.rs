use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_evaluate_typ;
use crate::tests::utils::fixture::load_vault_fixture;

/* computed field on schema */
// a schema with a valid computed field fixture has no diagnostics and computed_func is set
#[test]
fn schema_computed_field_should_populate_computed_func() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/ComputedValid.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema ComputedValid
  parent: Object
  fields:
    fullName: string [computed]
diagnostics: []"#
  );
}
