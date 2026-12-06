use super::fixtures::*;
use ropey::Rope;
use std::path::PathBuf;

// Cursor on a markdown link URL finds all references to the target file
#[test]
fn references_on_md_link_url_finds_usages() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let content_raw = r#"---
_type: Person
name: "Test"
---

[see alice](ali|ce.td)
"#;
  let (content, offset) = cursor(content_raw);
  let (analysis, uri) = setup(test_path, &content);
  let params = make_params(uri, &content, offset, false);
  let locations = find_references(&analysis, params).expect("should find references");
  // file.td has a markdown link to alice.td, and alice.td has _type: Person (ident ref)
  // The md link in file.td should be found
  assert!(
    locations
      .iter()
      .any(|location| location.uri.as_str().contains("file")),
    "should find the markdown link reference in file.td: {:?}",
    locations
      .iter()
      .map(|location| location.uri.as_str())
      .collect::<Vec<_>>()
  );
}

// Cursor on a markdown image URL also finds references
#[test]
fn references_on_md_image_url_finds_usages() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let content_raw = r#"---
_type: Person
name: "Test"
---

![photo](ali|ce.td)
"#;
  let (content, offset) = cursor(content_raw);
  let (analysis, uri) = setup(test_path, &content);
  let params = make_params(uri, &content, offset, false);
  let locations = find_references(&analysis, params).expect("should find references");
  assert!(
    locations
      .iter()
      .any(|location| location.uri.as_str().contains("file")),
    "should find the image reference in file.td"
  );
}

// Markdown link reference range covers the URL text, not the whole link
#[test]
fn references_md_link_range_covers_url_text() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let content_raw = r#"---
_type: Person
name: "Test"
---

[see alice](ali|ce.td)
"#;
  let (content, offset) = cursor(content_raw);
  let (analysis, uri) = setup(test_path.clone(), &content);
  let params = make_params(uri.clone(), &content, offset, false);
  let locations = find_references(&analysis, params).expect("should find references");
  let own = locations
    .iter()
    .find(|location| location.uri == uri)
    .expect("should find reference in file.td");
  // "alice.td" is on line 5 (0-indexed), inside the parentheses
  let rope = Rope::from(content.as_str());
  let start_offset =
    rope.line_to_char(own.range.start.line as usize) + own.range.start.character as usize;
  let end_offset =
    rope.line_to_char(own.range.end.line as usize) + own.range.end.character as usize;
  let selected: String = rope.slice(start_offset..end_offset).into();
  assert_eq!(
    selected, "alice.td",
    "reference range should cover just the URL text"
  );
}

// Absolute path markdown link (/alice.td) finds references
#[test]
fn references_on_md_link_absolute_path() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("sub/file.td");
  let content_raw = r#"---
_type: Person
name: "Test"
---

[see alice](/ali|ce.td)
"#;
  let (content, offset) = cursor(content_raw);
  let (analysis, uri) = setup_with_files(test_path.clone(), vec![(test_path, content.clone())]);
  let params = make_params(uri, &content, offset, false);
  let locations = find_references(&analysis, params).expect("should find references");
  assert!(
    !locations.is_empty(),
    "absolute path should resolve to alice.td and find references"
  );
}
