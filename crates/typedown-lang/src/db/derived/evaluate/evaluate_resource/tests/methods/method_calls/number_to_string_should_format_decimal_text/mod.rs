use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// num.to_string() returns the decimal representation
#[test]
fn number_to_string_should_format_decimal_text() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "num_method_call.td");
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
  result: "42"
}
(no diagnostics)"#
  );
}
