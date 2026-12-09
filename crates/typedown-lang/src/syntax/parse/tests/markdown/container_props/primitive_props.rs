use super::super::*;

/* number props */

// Numeric props produce NumberLit nodes inside MdContainerPropItem
#[test]
fn parse_body_should_produce_number_lit_nodes_for_numeric_container_props() {
  let tree = parse_body(
    r#"::: grid {cols=2 rows=10}
content
:::
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdContainerBlock
      ":::"
      " "
      "grid"
      (MdContainerPropBlock
        " "
        "{"
        (MdContainerPropItem
          "cols"
          "="
          (NumberLit
            "2"))
        " "
        (MdContainerPropItem
          "rows"
          "="
          (NumberLit
            "10"))
        "}")
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      ":::")
    "\n"))"#
  );
}

// Well-formed numeric prop produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_numeric_container_prop() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: grid {cols=2}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Decimal numeric prop produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_decimal_numeric_container_prop() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: grid {ratio=2.5}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "decimal prop values should parse without diagnostics, got: {diagnostics:?}"
  );
}

// Negative numeric prop produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_negative_numeric_container_prop() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: grid {offset=-1}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "negative prop values should parse without diagnostics, got: {diagnostics:?}"
  );
}

/* boolean props */

// Bare boolean props produce MdContainerPropItem nodes without value
#[test]
fn parse_body_should_produce_valueless_prop_items_for_bare_boolean_props() {
  let tree = parse_body(
    r#"::: card {collapsed bordered}
content
:::
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdContainerBlock
      ":::"
      " "
      "card"
      (MdContainerPropBlock
        " "
        "{"
        (MdContainerPropItem
          "collapsed")
        " "
        (MdContainerPropItem
          "bordered")
        "}")
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      ":::")
    "\n"))"#
  );
}

// Bare boolean prop produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_bare_boolean_container_prop() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: card {collapsed}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

/* string props */

// String props produce StringLit nodes inside MdContainerPropItem
#[test]
fn parse_body_should_produce_string_lit_nodes_for_quoted_string_container_props() {
  let tree = parse_body(
    r#"::: card {title="Hello" variant="wide"}
content
:::
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdContainerBlock
      ":::"
      " "
      "card"
      (MdContainerPropBlock
        " "
        "{"
        (MdContainerPropItem
          "title"
          "="
          (StringLit
            "\""
            "Hello"
            "\""))
        " "
        (MdContainerPropItem
          "variant"
          "="
          (StringLit
            "\""
            "wide"
            "\""))
        "}")
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      ":::")
    "\n"))"#
  );
}

// Props before leading slot separator produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_container_with_props_and_leading_slot_separator() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: tabs {variant="pill"}
=== one
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "a container with props may start with a slot separator, got: {diagnostics:?}"
  );
}

// Valueless (key-only) prop produces MdContainerPropItem with no = or value
#[test]
fn parse_body_should_produce_valueless_prop_item_for_key_only_prop() {
  let tree = parse_body(
    r#"::: card {collapsed}
content
:::
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdContainerBlock
      ":::"
      " "
      "card"
      (MdContainerPropBlock
        " "
        "{"
        (MdContainerPropItem
          "collapsed")
        "}")
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      ":::")
    "\n"))"#
  );
}

// Well-formed prop block produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_valid_container_prop_block() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: card {title="Hello" variant="wide"}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}
