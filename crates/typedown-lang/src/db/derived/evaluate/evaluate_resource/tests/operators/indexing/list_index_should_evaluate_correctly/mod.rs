use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// list[n] evaluates the list and returns the nth element
#[test]
fn list_index_should_evaluate_correctly() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "list_index.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: 10 | 20 | 30 }) {
  _content: ""
  result: 20
}
diagnostics: []"#
  );
}
