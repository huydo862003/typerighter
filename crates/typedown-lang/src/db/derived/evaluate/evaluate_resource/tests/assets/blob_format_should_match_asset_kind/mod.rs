use crate::db::derived::evaluate::evaluate_resource::tests::utils::render_blob_formats;
use crate::db::types::AssetKind;

// each AssetKind produces the correct format string in the blob object
#[test]
fn blob_format_should_match_asset_kind() {
  let output = render_blob_formats(&[
    AssetKind::Pdf,
    AssetKind::Svg,
    AssetKind::Png,
    AssetKind::Jpg,
    AssetKind::Webp,
    AssetKind::UnknownBinary,
  ]);
  assert_eq!(
    output,
    r#"Pdf -> blob(format="pdf")
Svg -> blob(format="svg")
Png -> blob(format="png")
Jpg -> blob(format="jpg")
Webp -> blob(format="webp")
UnknownBinary -> blob(format="unknown")"#
  );
}
