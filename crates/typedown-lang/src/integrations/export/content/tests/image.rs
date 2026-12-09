use super::super::image::*;

/* image dimension parsing */

// PNG dimensions are read from the IHDR chunk
#[test]
fn export_png_dimensions_should_parse_correctly() {
  let data = include_bytes!("fixtures/1x1.png");
  let dimension = get_image_dimensions(&mut &data[..]).expect("should parse PNG");
  assert_eq!((dimension.width, dimension.height), (1, 1));
}

// Unrecognized format returns None
#[test]
fn export_unknown_format_should_return_none() {
  assert!(get_image_dimensions(&mut &b"not an image"[..]).is_none());
}

// SVG with viewBox attribute returns viewBox width/height
#[test]
fn export_svg_with_viewbox_should_parse_dimensions() {
  let svg = br#"<svg viewBox="0 0 100 50" xmlns="http://www.w3.org/2000/svg"></svg>"#;
  let dimension = get_image_dimensions(&mut &svg[..]).expect("should parse SVG viewBox");
  assert_eq!((dimension.width, dimension.height), (100, 50));
}

// SVG with explicit width/height attributes uses those values
#[test]
fn export_svg_with_explicit_dimensions_should_parse_attributes() {
  let svg = br#"<svg width="200" height="100" xmlns="http://www.w3.org/2000/svg"></svg>"#;
  let dimension = get_image_dimensions(&mut &svg[..]).expect("should parse SVG width/height");
  assert_eq!((dimension.width, dimension.height), (200, 100));
}
