use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

/* null values */

// null literal evaluates to TdNullObj
#[test]
fn null_value_should_evaluate_to_null_obj() {
  let (db, project, file) = load_local_vault(file!(), "fixtures/null_type", "null_value.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: null }) {
  _content: ""
  result: null
}
(no diagnostics)"#
  );
}
