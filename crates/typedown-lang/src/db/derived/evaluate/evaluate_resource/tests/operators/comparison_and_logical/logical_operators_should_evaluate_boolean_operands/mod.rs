use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// && and || produce the expected bool result
#[test]
fn logical_operators_should_evaluate_boolean_operands() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "logical_ops.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ and_false: boolean, or_true: boolean }) {
  _content: ""
  and_false: false
  or_true: true
}
(no diagnostics)"#
  );
}
