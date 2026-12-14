use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// SVG file loaded from fixture vault is recognized as an asset and evaluates to a blob
#[test]
fn asset_file_should_evaluate_to_blob() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "icon.svg");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: asset
value: blob(format="svg")
(no diagnostics)"#
  );
}
