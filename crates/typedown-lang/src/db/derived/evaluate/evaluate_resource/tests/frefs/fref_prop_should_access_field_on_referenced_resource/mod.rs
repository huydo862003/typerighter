use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// fref("file.td").prop evaluates the referenced resource and accesses a field on it
#[test]
fn fref_prop_should_access_field_on_referenced_resource() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "fref_prop.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: string }) {
  _content: ""
  result: "Alice"
}
(no diagnostics)"#
  );
}
