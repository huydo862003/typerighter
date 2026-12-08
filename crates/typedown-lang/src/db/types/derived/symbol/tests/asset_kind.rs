use crate::db::types::derived::symbol::AssetKind;

/* image formats */

#[test]
// PNG is an image
fn asset_kind_should_identify_png_as_image() {
  let output = AssetKind::Png.is_image();
  assert!(output);
}

#[test]
// JPG is an image
fn asset_kind_should_identify_jpg_as_image() {
  let output = AssetKind::Jpg.is_image();
  assert!(output);
}

#[test]
// SVG is an image
fn asset_kind_should_identify_svg_as_image() {
  let output = AssetKind::Svg.is_image();
  assert!(output);
}

#[test]
// WebP is an image
fn asset_kind_should_identify_webp_as_image() {
  let output = AssetKind::Webp.is_image();
  assert!(output);
}

/* non-image formats */

#[test]
// PDF is not an image
fn asset_kind_should_not_identify_pdf_as_image() {
  let output = AssetKind::Pdf.is_image();
  assert!(!output);
}

#[test]
// unknown binary is not an image
fn asset_kind_should_not_identify_unknown_binary_as_image() {
  let output = AssetKind::UnknownBinary.is_image();
  assert!(!output);
}
