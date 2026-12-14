use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// vault.from_nodes(Person).count() returns the total number of matching resources
#[test]
fn vault_query_count_should_return_matching_resource_count() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "vault_query_count.td");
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
  result: 3
}
(no diagnostics)"#
  );
}
