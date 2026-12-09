use super::super::*;

/* container shorthand */

// Simple [[[label]]] shorthand produces MdContainerShorthand node
#[test]
fn parse_body_should_produce_container_shorthand_for_triple_bracket_syntax() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[toc]]]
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
      "toc"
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

/* kebab-case labels */

// Kebab-case container label produces label tokens with hyphen
#[test]
fn parse_body_should_produce_container_block_with_hyphen_tokens_for_kebab_case_label() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"::: directory-index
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
      "directory"
      "-"
      "index"
      "\n"
      ":::")
    "\n"))"#
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Space after ::: is optional — ::: td-alert produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_container_with_spaced_kebab_label() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: td-alert
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics for '::: td-alert', got: {diagnostics:?}"
  );
}

// No space after ::: — :::td-alert produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_container_with_no_space_before_kebab_label() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#":::td-alert
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics for ':::td-alert', got: {diagnostics:?}"
  );
}

// Kebab-case [[[label]]] shorthand produces MdContainerShorthand with hyphen tokens
#[test]
fn parse_body_should_produce_container_shorthand_with_hyphen_tokens_for_kebab_case_label() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[directory-index]]]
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
      "directory"
      "-"
      "index"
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

// Spaced [[[ label ]]] shorthand preserves whitespace tokens inside brackets
#[test]
fn parse_body_should_produce_container_shorthand_with_space_tokens_for_spaced_triple_bracket_syntax()
 {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[ toc ]]]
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
      "toc"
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

/* containers after other blocks */

// Container after a list item with blank line produces both nodes at top level
#[test]
fn parse_body_should_produce_container_block_after_bullet_list_item_with_indented_content() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- item

    indented content

::: details Title

content

:::

## Heading
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
  assert_eq!(
    tree,
    r###"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "item"))
        "\n"
        "\n"
        (MdPrefix
          " "
          " ")
        " "
        " "
        (MdParagraph
          (MdText
            "indented"
            " "
            "content"))))
    "\n"
    "\n"
    (MdContainerBlock
      ":::"
      " "
      "details"
      " "
      "Title"
      "\n"
      (MdContainerSlot
        "\n"
        (MdParagraph
          (MdText
            "content")))
      "\n"
      "\n"
      ":::")
    "\n"
    "\n"
    (MdHeading
      "##"
      " "
      (MdText
        "Heading"))
    "\n"))"###
  );
}

// Two sequential containers produce two MdContainerBlock nodes
#[test]
fn parse_body_should_produce_two_container_blocks_for_sequential_containers() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"::: details Solution

content

:::

::: details Solution

more content

:::

### Heading
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
  assert_eq!(
    tree,
    r####"(SourceFile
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
      "details"
      " "
      "Solution"
      "\n"
      (MdContainerSlot
        "\n"
        (MdParagraph
          (MdText
            "content")))
      "\n"
      "\n"
      ":::")
    "\n"
    "\n"
    (MdContainerBlock
      ":::"
      " "
      "details"
      " "
      "Solution"
      "\n"
      (MdContainerSlot
        "\n"
        (MdParagraph
          (MdText
            "more"
            " "
            "content")))
      "\n"
      "\n"
      ":::")
    "\n"
    "\n"
    (MdHeading
      "###"
      " "
      (MdText
        "Heading"))
    "\n"))"####
  );
}
