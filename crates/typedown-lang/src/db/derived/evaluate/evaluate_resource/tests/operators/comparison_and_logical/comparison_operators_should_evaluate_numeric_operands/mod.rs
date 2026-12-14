use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// comparison operators produce expected bool results for numeric operands
#[test]
fn comparison_operators_should_evaluate_numeric_operands() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "comparison_ops.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ eq: boolean, ge: boolean, gt: boolean, le: boolean, lt: boolean, ne: boolean }) {
  _content: ""
  eq: true
  ge: true
  gt: true
  le: true
  lt: true
  ne: true
}
(no diagnostics)"#
  );
}
