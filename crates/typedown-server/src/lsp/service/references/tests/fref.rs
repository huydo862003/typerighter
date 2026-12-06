use super::fixtures::*;
use std::path::PathBuf;

// Cursor on a fref argument returns a location whose range covers just the path string
#[test]
fn references_on_fref_range_covers_path_string() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let content_with_fref = r#"---
_type: Person
name: fref("./ali|ce.td")
---
"#;
  let (content, offset) = cursor(content_with_fref);
  let (analysis, uri) = setup(test_path.clone(), &content);
  let params = make_params(uri.clone(), &content, offset, false);
  let locations = find_references(&analysis, params).expect("should find fref references");
  let fref_location = locations
    .iter()
    .find(|location| location.uri == uri)
    .expect("should include file.td (the fref site)");
  // the fref call is on line 2
  // ./alice.td starts right after the opening quote at col 12, ends at col 22
  assert_eq!(fref_location.range.start.line, 2, "fref is on line 2");
  assert_eq!(
    fref_location.range.start.character, 12,
    "path string starts at col 12 (after opening quote)"
  );
  assert_eq!(
    fref_location.range.end.character, 22,
    "path string ends at col 22"
  );
}
