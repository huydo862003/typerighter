use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// string.to_string() returns the same string value
#[test]
fn string_to_string_should_produce_same_value() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "str_method_call.td");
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
  result: "hello"
}
(no diagnostics)"#
  );
}
