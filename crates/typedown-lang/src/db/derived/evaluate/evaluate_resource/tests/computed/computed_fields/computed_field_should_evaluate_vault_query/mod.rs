use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// computed field using a vault query evaluates to the query result count
#[test]
fn computed_field_should_evaluate_vault_query() {
  let (db, project, file) =
    load_relative_vault(file!(), "fixture", "computed_vault_query_resource.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: ComputedVaultQuery {
  _content: ""
  _type: type(schema ComputedVaultQuery [name, personCount])
  name: "Test"
  personCount: 2
}
diagnostics: []"#
  );
}
