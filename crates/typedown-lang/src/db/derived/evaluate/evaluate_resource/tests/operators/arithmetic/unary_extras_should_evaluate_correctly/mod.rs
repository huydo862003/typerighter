use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// unary + is identity, ~ is logical not
#[test]
fn unary_extras_should_evaluate_correctly() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "unary_extras.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ logical_not_false: boolean, logical_not_num: boolean, logical_not_true: boolean, pos: number }) {
  _content: ""
  logical_not_false: true
  logical_not_num: false
  logical_not_true: false
  pos: 5
}
(no diagnostics)"#
  );
}
