use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// 1 + 2 evaluates to 3
#[test]
fn binary_add_should_evaluate_to_sum() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "binary_valid.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: number }) {
  _content: ""
  result: 3
}
diagnostics: []"#
  );
}
