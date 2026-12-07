use super::parse_body;

#[test]
fn parse_footnote_ref_numeric() {
  let tree = parse_body(
    r#"text[^1] more
"#,
  );
  assert!(
    tree.contains("MdFootnoteRef"),
    "should parse footnote ref: {tree}"
  );
  assert!(tree.contains("\"1\""), "should contain label '1': {tree}");
}

#[test]
fn parse_footnote_ref_alpha() {
  let tree = parse_body(
    r#"text[^note] more
"#,
  );
  assert!(
    tree.contains("MdFootnoteRef"),
    "should parse footnote ref: {tree}"
  );
  assert!(
    tree.contains("\"note\""),
    "should contain label 'note': {tree}"
  );
}

#[test]
fn parse_footnote_definition() {
  let tree = parse_body(
    r#"[^1]: This is a footnote
"#,
  );
  assert!(
    tree.contains("MdFootnoteDefinition"),
    "should parse footnote definition: {tree}"
  );
}

#[test]
fn parse_footnote_definition_with_inline() {
  let tree = parse_body(
    r#"[^1]: **bold** footnote
"#,
  );
  assert!(
    tree.contains("MdFootnoteDefinition"),
    "should parse footnote definition: {tree}"
  );
  assert!(
    tree.contains("MdBold"),
    "should contain bold inside definition: {tree}"
  );
}

#[test]
fn parse_footnote_in_paragraph() {
  let tree = parse_body(
    r#"First[^1] and second[^2] refs
"#,
  );
  let count = tree.matches("MdFootnoteRef").count();
  assert_eq!(count, 2, "should have 2 footnote refs: {tree}");
}

#[test]
fn parse_footnote_ref_and_definition() {
  let tree = parse_body(
    r#"Text with ref[^abc]

[^abc]: The definition
"#,
  );
  assert!(tree.contains("MdFootnoteRef"), "should have ref: {tree}");
  assert!(
    tree.contains("MdFootnoteDefinition"),
    "should have definition: {tree}"
  );
}
