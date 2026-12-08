use super::super::*;

/* blank lines inside containers */

// Blank line before closing ::: is part of the slot
#[test]
fn parse_body_should_produce_container_block_with_blank_line_before_closing_delimiter() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"::: note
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
      " "
      "note"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      "\n"
      ":::")
    "\n"))"#
  );
}

// Multiple blank lines before closing ::: are all included in the container
#[test]
fn parse_body_should_produce_container_block_with_multiple_blank_lines_before_closing_delimiter() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"::: note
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
      " "
      "note"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      "\n"
      "\n"
      "\n"
      ":::")
    "\n"))"#
  );
}

// Blank line between first slot content and separator produces empty slot node
#[test]
fn parse_body_should_produce_empty_slot_node_for_blank_line_before_slot_separator() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"::: tabs
first

=== second
second content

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
      " "
      "tabs"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "first")))
      "\n"
      (MdContainerSlot)
      "\n"
      (MdContainerSlotSeparator
        "==="
        " "
        "second"
        "\n")
      (MdContainerSlot
        (MdParagraph
          (MdText
            "second"
            " "
            "content")))
      "\n"
      "\n"
      ":::")
    "\n"))"#
  );
}

/* containers nested in lists */

// Container nested inside ordered list item produces MdContainerBlock inside MdOrderedListItem
#[test]
fn parse_body_should_produce_container_block_nested_inside_ordered_list_item() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"1. Item one.
2. Item two.
   ::: details Title
   - Point A.
   - Point B.

   Summary.
   :::

## Next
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
    (MdOrderedList
      (MdOrderedListItem
        "1"
        "."
        " "
        (MdParagraph
          (MdText
            "Item"
            " "
            "one"
            ".")))
      "\n"
      (MdOrderedListItem
        "2"
        "."
        " "
        (MdParagraph
          (MdText
            "Item"
            " "
            "two"
            "."))
        "\n"
        (MdPrefix
          " "
          " "
          " ")
        (MdContainerBlock
          ":::"
          " "
          "details"
          " "
          "Title"
          "\n"
          (MdContainerSlot
            (MdPrefix
              " "
              " "
              " ")
            (MdBulletList
              (MdBulletListItem
                "-"
                " "
                (MdParagraph
                  (MdText
                    "Point"
                    " "
                    "A"
                    ".")))
              "\n"
              (MdPrefix
                " "
                " "
                " ")
              (MdBulletListItem
                "-"
                " "
                (MdParagraph
                  (MdText
                    "Point"
                    " "
                    "B"
                    "."))))
            "\n"
            "\n"
            (MdPrefix
              " "
              " "
              " ")
            (MdParagraph
              (MdText
                "Summary"
                ".")))
          "\n"
          (MdPrefix
            " "
            " "
            " ")
          ":::")))
    "\n"
    "\n"
    (MdHeading
      "##"
      " "
      (MdText
        "Next"))
    "\n"))"###
  );
}

// Container nested inside bullet list item produces MdContainerBlock inside MdBulletListItem
#[test]
fn parse_body_should_produce_container_block_nested_inside_bullet_list_item() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- Item one.
- Item two.
  ::: note
  Some content.
  :::

## Next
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
            "Item"
            " "
            "one"
            ".")))
      "\n"
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "Item"
            " "
            "two"
            "."))
        "\n"
        (MdPrefix
          " "
          " ")
        (MdContainerBlock
          ":::"
          " "
          "note"
          "\n"
          (MdContainerSlot
            (MdPrefix
              " "
              " ")
            (MdParagraph
              (MdText
                "Some"
                " "
                "content"
                ".")))
          "\n"
          (MdPrefix
            " "
            " ")
          ":::")))
    "\n"
    "\n"
    (MdHeading
      "##"
      " "
      (MdText
        "Next"))
    "\n"))"###
  );
}

// Container nested inside deeply nested bullet list item produces correct prefix structure
#[test]
fn parse_body_should_produce_container_block_nested_inside_deeply_nested_bullet_list_item() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- Outer
  - Inner
    ::: warning
    Deep content.
    :::

## Next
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
            "Outer"))
        "\n"
        (MdPrefix
          " "
          " ")
        (MdBulletList
          (MdBulletListItem
            "-"
            " "
            (MdParagraph
              (MdText
                "Inner"))
            "\n"
            (MdPrefix
              " "
              " "
              " "
              " ")
            (MdContainerBlock
              ":::"
              " "
              "warning"
              "\n"
              (MdContainerSlot
                (MdPrefix
                  " "
                  " "
                  " "
                  " ")
                (MdParagraph
                  (MdText
                    "Deep"
                    " "
                    "content"
                    ".")))
              "\n"
              (MdPrefix
                " "
                " "
                " "
                " ")
              ":::")))))
    "\n"
    "\n"
    (MdHeading
      "##"
      " "
      (MdText
        "Next"))
    "\n"))"###
  );
}

// Container with slots nested inside ordered list item produces correct slot separator structure
#[test]
fn parse_body_should_produce_slot_separator_inside_container_nested_in_ordered_list_item() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"1. Item.
   ::: tabs
   First tab.
   === second
   Second tab.
   :::

## Next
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
    (MdOrderedList
      (MdOrderedListItem
        "1"
        "."
        " "
        (MdParagraph
          (MdText
            "Item"
            "."))
        "\n"
        (MdPrefix
          " "
          " "
          " ")
        (MdContainerBlock
          ":::"
          " "
          "tabs"
          "\n"
          (MdContainerSlot
            (MdPrefix
              " "
              " "
              " ")
            (MdParagraph
              (MdText
                "First"
                " "
                "tab"
                ".")))
          "\n"
          (MdPrefix
            " "
            " "
            " ")
          (MdContainerSlotSeparator
            "==="
            " "
            "second"
            "\n")
          (MdContainerSlot
            (MdPrefix
              " "
              " "
              " ")
            (MdParagraph
              (MdText
                "Second"
                " "
                "tab"
                ".")))
          "\n"
          (MdPrefix
            " "
            " "
            " ")
          ":::")))
    "\n"
    "\n"
    (MdHeading
      "##"
      " "
      (MdText
        "Next"))
    "\n"))"###
  );
}

// Container at exact prefix indent inside bullet list produces MdContainerBlock inside MdBulletListItem
#[test]
fn parse_body_should_produce_container_block_inside_bullet_list_item_at_exact_prefix_indent() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- item
  ::: note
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "item"))
        "\n"
        (MdPrefix
          " "
          " ")
        (MdContainerBlock
          ":::"
          " "
          "note"
          "\n"
          (MdContainerSlot
            (MdPrefix
              " "
              " ")
            (MdParagraph
              (MdText
                "content")))
          "\n"
          (MdPrefix
            " "
            " ")
          ":::")))
    "\n"))"#
  );
}

// Container at exact prefix indent inside ordered list produces MdContainerBlock inside MdOrderedListItem
#[test]
fn parse_body_should_produce_container_block_inside_ordered_list_item_at_exact_prefix_indent() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"1. item
   ::: note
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
    (MdOrderedList
      (MdOrderedListItem
        "1"
        "."
        " "
        (MdParagraph
          (MdText
            "item"))
        "\n"
        (MdPrefix
          " "
          " "
          " ")
        (MdContainerBlock
          ":::"
          " "
          "note"
          "\n"
          (MdContainerSlot
            (MdPrefix
              " "
              " "
              " ")
            (MdParagraph
              (MdText
                "content")))
          "\n"
          (MdPrefix
            " "
            " "
            " ")
          ":::")))
    "\n"))"#
  );
}

/* nested containers */

// :::inner inside :::outer is parsed as nested container, not as close token
#[test]
fn parse_body_should_produce_nested_container_block_for_inner_triple_colon_without_space() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::outer
:::inner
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

// ::: inner (with space) inside :::outer is parsed as nested container
#[test]
fn parse_body_should_produce_nested_container_block_for_inner_triple_colon_with_space() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::outer
::: inner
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
          " "
          "inner"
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

// Bare ::: on its own line is still recognized as closing delimiter
#[test]
fn parse_body_should_produce_container_block_closed_by_bare_triple_colon() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::note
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
      "note"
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

// Nested container with indentation produces at least two MdContainerBlock nodes
#[test]
fn parse_body_should_produce_nested_container_blocks_for_indented_inner_containers() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::grid{columns=3}
  :::grid-cell
  Alpha
  :::
  :::grid-cell
  Beta
  :::
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
  assert!(
    tree.match_indices("MdContainerBlock").count() >= 2,
    "should have nested containers, got: {tree}"
  );
}
