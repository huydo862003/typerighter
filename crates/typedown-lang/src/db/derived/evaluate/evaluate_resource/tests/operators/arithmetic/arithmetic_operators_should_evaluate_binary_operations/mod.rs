use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// -, *, /, %, ** all produce the expected numeric result
#[test]
fn arithmetic_operators_should_evaluate_binary_operations() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "arithmetic_ops.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ div: number, mod: number, mul: number, pow: number, sub: number }) {
  _content: ""
  div: 2.5
  mod: 1
  mul: 12
  pow: 256
  sub: 7
}
(no diagnostics)"#
  );
}
