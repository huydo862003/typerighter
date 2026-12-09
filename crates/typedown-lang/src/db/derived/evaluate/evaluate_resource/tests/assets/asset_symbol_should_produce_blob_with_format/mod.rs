use crate::db::derived::evaluate::evaluate_resource::tests::utils::render_asset_symbol;
use crate::db::types::AssetKind;

// asset symbol constructed manually evaluates to a TdBlobObj with the correct format field
#[test]
fn asset_symbol_should_produce_blob_with_format() {
  let output = render_asset_symbol("/vault/_assets/photo.png", AssetKind::Png);
  assert_eq!(
    output,
    r#"symbol_kind: asset
value: blob(format="png")
diagnostics: []"#
  );
}
