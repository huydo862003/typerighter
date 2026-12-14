use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// unary - negates the number
#[test]
fn unary_negation_should_evaluate_correctly() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "unary_valid.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: number }) {
  _content: ""
  result: -42
}
(no diagnostics)"#
  );
}
