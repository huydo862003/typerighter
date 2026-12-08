use super::parse_body;

/* footnote references */

// Numeric footnote ref produces MdFootnoteRef with numeric label
#[test]
fn parse_body_should_produce_footnote_ref_for_numeric_label() {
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

// Alpha footnote ref produces MdFootnoteRef with text label
#[test]
fn parse_body_should_produce_footnote_ref_for_alpha_label() {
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

// Mixed alphanumeric footnote ref produces MdFootnoteRef with all label tokens
#[test]
fn parse_body_should_produce_footnote_ref_for_mixed_alphanumeric_label() {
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

// Hyphenated footnote ref produces MdFootnoteRef with hyphen token
#[test]
fn parse_body_should_produce_footnote_ref_for_hyphenated_label() {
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

// Multiple footnote refs in same paragraph produces two MdFootnoteRef nodes
#[test]
fn parse_body_should_produce_multiple_footnote_refs_in_paragraph() {
  let tree = parse_body(
    r#"First[^1] and second[^2] refs
"#,
  );
  let count = tree.matches("MdFootnoteRef").count();
  assert_eq!(count, 2, "should have 2 footnote refs: {tree}");
}

/* footnote definitions */

// Footnote definition produces MdFootnoteDefinition node
#[test]
fn parse_body_should_produce_footnote_definition_for_bracket_caret_colon_syntax() {
  let tree = parse_body(
    r#"[^1]: This is a footnote
"#,
  );
  assert!(
    tree.contains("MdFootnoteDefinition"),
    "should parse footnote definition: {tree}"
  );
}

// Footnote definition with inline markup produces MdBold inside definition
#[test]
fn parse_body_should_produce_bold_inside_footnote_definition() {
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

// Mixed alphanumeric definition produces MdFootnoteDefinition with all label tokens
#[test]
fn parse_body_should_produce_footnote_definition_for_mixed_alphanumeric_label() {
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

// Hyphenated definition produces MdFootnoteDefinition with hyphen token
#[test]
fn parse_body_should_produce_footnote_definition_for_hyphenated_label() {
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

// Two consecutive definitions produce two MdFootnoteDefinition nodes
#[test]
fn parse_body_should_produce_two_footnote_definitions_for_consecutive_definitions() {
  let tree = parse_body("[^a]: First\n[^b]: Second\n");
  let count = tree.matches("MdFootnoteDefinition").count();
  assert_eq!(count, 2, "should parse two consecutive definitions: {tree}");
}

/* ref and definition pairs */

// Footnote ref and definition in same body produces both nodes
#[test]
fn parse_body_should_produce_both_footnote_ref_and_definition() {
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

// Mixed alphanumeric ref and matching definition produces both with correct tokens
#[test]
fn parse_body_should_produce_footnote_ref_and_definition_for_mixed_label() {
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
