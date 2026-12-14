use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// string[n] returns the nth character as a string
#[test]
fn string_index_should_evaluate_correctly() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "str_index.td");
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
  result: "e"
}
(no diagnostics)"#
  );
}
