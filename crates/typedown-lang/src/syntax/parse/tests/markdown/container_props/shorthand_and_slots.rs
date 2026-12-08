use super::super::*;

/* props with slots */

// Container with props and slots produces both MdContainerPropBlock and MdContainerSlotSeparator nodes
#[test]
fn parse_body_should_produce_prop_block_and_slot_separator_for_container_with_props_and_slots() {
  let tree = parse_body(
    r#"::: tabs {variant="pill"}
first
=== second
more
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
      "tabs"
      (MdContainerPropBlock
        " "
        "{"
        (MdContainerPropItem
          "variant"
          "="
          (StringLit
            "\""
            "pill"
            "\""))
        "}")
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "first")))
      "\n"
      (MdContainerSlotSeparator
        "==="
        " "
        "second"
        "\n")
      (MdContainerSlot
        (MdParagraph
          (MdText
            "more")))
      "\n"
      ":::")
    "\n"))"#
  );
}

/* shorthand with props */

// [[[label {prop=val}]]] shorthand with props produces MdContainerShorthand with prop block
#[test]
fn parse_body_should_produce_container_shorthand_with_prop_block_for_shorthand_with_props() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[grid {cols=2}]]]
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
    (MdContainerShorthand
      "["
      "["
      "["
      "grid"
      (MdContainerPropBlock
        " "
        "{"
        (MdContainerPropItem
          "cols"
          "="
          (NumberLit
            "2"))
        "}")
      "]"
      "]"
      "]")
    "\n"))"#
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Props directly after label with no space produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_container_with_props_directly_after_label() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#":::td-alert{kind="info"}
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    r#"should produce no diagnostics for ':::td-alert{{kind="info"}}', got: {diagnostics:?}"#
  );
}

// Quoted string props in shorthand produce StringLit nodes inside prop block
#[test]
fn parse_body_should_produce_string_lit_nodes_for_quoted_string_props_in_shorthand() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[icon-row {td="document" lucide="file-text"}]]]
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
    (MdContainerShorthand
      "["
      "["
      "["
      "icon"
      "-"
      "row"
      (MdContainerPropBlock
        " "
        "{"
        (MdContainerPropItem
          "td"
          "="
          (StringLit
            "\""
            "document"
            "\""))
        " "
        (MdContainerPropItem
          "lucide"
          "="
          (StringLit
            "\""
            "file-text"
            "\""))
        "}")
      "]"
      "]"
      "]")
    "\n"))"#
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Spaced [[[ label {props} ]]] shorthand preserves space tokens and prop block
#[test]
fn parse_body_should_produce_container_shorthand_with_space_tokens_and_prop_block_for_spaced_form()
{
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[ icon-row {td="document" lucide="file-text"} ]]]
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
    (MdContainerShorthand
      "["
      "["
      "["
      " "
      "icon"
      "-"
      "row"
      (MdContainerPropBlock
        " "
        "{"
        (MdContainerPropItem
          "td"
          "="
          (StringLit
            "\""
            "document"
            "\""))
        " "
        (MdContainerPropItem
          "lucide"
          "="
          (StringLit
            "\""
            "file-text"
            "\""))
        "}")
      " "
      "]"
      "]"
      "]")
    "\n"))"#
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

/* kebab-case prop keys */

// Kebab-case prop key produces prop item with hyphen tokens
#[test]
fn parse_body_should_produce_prop_item_with_hyphen_tokens_for_kebab_case_prop_key() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::grid{col-span=2}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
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
      "grid"
      (MdContainerPropBlock
        "{"
        (MdContainerPropItem
          "col"
          "-"
          "span"
          "="
          (NumberLit
            "2"))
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

// Multiple kebab-case prop keys produce multiple prop items with hyphen tokens
#[test]
fn parse_body_should_produce_multiple_prop_items_with_hyphen_tokens_for_multiple_kebab_case_prop_keys()
 {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::grid{col-span=2 row-span=3}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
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
      "grid"
      (MdContainerPropBlock
        "{"
        (MdContainerPropItem
          "col"
          "-"
          "span"
          "="
          (NumberLit
            "2"))
        " "
        (MdContainerPropItem
          "row"
          "-"
          "span"
          "="
          (NumberLit
            "3"))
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

/* nested containers with props */

// Nested container with props produces MdContainerPropBlock inside nested MdContainerBlock
#[test]
fn parse_body_should_produce_nested_container_block_with_prop_block_for_inner_container_with_props()
{
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::outer
:::inner{key=1}
content
:::
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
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
      "outer"
      "\n"
      (MdContainerSlot
        (MdContainerBlock
          ":::"
          "inner"
          (MdContainerPropBlock
            "{"
            (MdContainerPropItem
              "key"
              "="
              (NumberLit
                "1"))
            "}")
          "\n"
          (MdContainerSlot
            (MdParagraph
              (MdText
                "content")))
          "\n"
          ":::"))
      "\n"
      ":::")
    "\n"))"#
  );
}
