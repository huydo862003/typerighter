use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// string interpolation evaluates embedded expressions and concatenates the parts
#[test]
fn string_interpolation_should_evaluate_embedded_expressions() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "str_interp.td");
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
  result: "hello 42"
}
(no diagnostics)"#
  );
}
