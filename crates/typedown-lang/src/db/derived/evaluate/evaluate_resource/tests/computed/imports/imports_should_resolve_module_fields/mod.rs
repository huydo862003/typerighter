use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// _imports fields resolve to values from imported modules
#[test]
fn imports_should_resolve_module_fields() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "with_imports.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r##"symbol_kind: resource
value: product({ _imports: { colors: "./_partials/colors.td" }, brand: "#4F6BCA" }) {
  _content: ""
  _imports: product({ colors: "./_partials/colors.td" }) {
    colors: "./_partials/colors.td"
  }
  brand: "#4F6BCA"
}
(no diagnostics)"##
  );
}
