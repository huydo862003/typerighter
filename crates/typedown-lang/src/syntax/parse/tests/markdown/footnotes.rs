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

#[test]
fn parse_footnote_ref_mixed_alphanumeric() {
  let tree = parse_body("text[^l2] more\n");
  assert!(
    tree.contains(
      r#"(MdFootnoteRef
        "["
        "^"
        "l"
        "2"
        "]")"#
    ),
    "[^l2] should parse as a single MdFootnoteRef: {tree}"
  );
}

#[test]
fn parse_footnote_ref_with_hyphen() {
  let tree = parse_body("text[^my-note] more\n");
  assert!(
    tree.contains(
      r#"(MdFootnoteRef
        "["
        "^"
        "my"
        "-"
        "note"
        "]")"#
    ),
    "[^my-note] should parse as a single MdFootnoteRef: {tree}"
  );
}

#[test]
fn parse_footnote_definition_mixed_alphanumeric() {
  let tree = parse_body("[^l2]: Definition for l2\n");
  assert!(
    tree.contains(
      r#"(MdFootnoteDefinition
      "["
      "^"
      "l"
      "2"
      "]"
      ":"#
    ),
    "[^l2]: should parse as MdFootnoteDefinition: {tree}"
  );
}

#[test]
fn parse_footnote_definition_with_hyphen() {
  let tree = parse_body("[^my-note]: A hyphenated label\n");
  assert!(
    tree.contains(
      r#"(MdFootnoteDefinition
      "["
      "^"
      "my"
      "-"
      "note"
      "]"
      ":"#
    ),
    "[^my-note]: should parse as MdFootnoteDefinition: {tree}"
  );
}

#[test]
fn parse_footnote_ref_and_definition_mixed_label() {
  let tree = parse_body(
    r#"Text with ref[^l2]

[^l2]: The definition
"#,
  );
  assert!(
    tree.contains(
      r#"(MdFootnoteRef
        "["
        "^"
        "l"
        "2"
        "]")"#
    ),
    "should have ref [^l2]: {tree}"
  );
  assert!(
    tree.contains(
      r#"(MdFootnoteDefinition
      "["
      "^"
      "l"
      "2"
      "]"
      ":"#
    ),
    "should have definition [^l2]: {tree}"
  );
}

#[test]
fn parse_consecutive_footnote_definitions() {
  let tree = parse_body("[^a]: First\n[^b]: Second\n");
  let count = tree.matches("MdFootnoteDefinition").count();
  assert_eq!(count, 2, "should parse two consecutive definitions: {tree}");
}
