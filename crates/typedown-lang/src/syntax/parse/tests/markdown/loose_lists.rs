use super::{parse_body, parse_body_with_diagnostics};

/* bullet lists with blank lines */

// Blank line between items keeps items in the same MdBulletList
#[test]
fn parse_body_should_produce_single_bullet_list_for_items_separated_by_blank_line() {
  let tree = parse_body(
    r#"- item 1

- item 2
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "1")))
      "\n"
      "\n"
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "2"))))
    "\n"))"#
  );
}

// Blank line before continuation paragraph nests paragraph inside list item
#[test]
fn parse_body_should_produce_continuation_paragraph_inside_bullet_list_item_after_blank_line() {
  let tree = parse_body(
    r#"- item 1

    continuation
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "1"))
        "\n"
        "\n"
        (MdPrefix
          " "
          " ")
        " "
        " "
        (MdParagraph
          (MdText
            "continuation"))))
    "\n"))"#
  );
}

// Blank line before nested list nests it inside parent list item
#[test]
fn parse_body_should_produce_nested_bullet_list_inside_list_item_after_blank_line() {
  let tree = parse_body(
    r#"- parent

  - child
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "parent"))
        "\n"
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
                "child"))))))
    "\n"))"#
  );
}

// Blank line before blockquote nests it inside list item
#[test]
fn parse_body_should_produce_blockquote_inside_bullet_list_item_after_blank_line() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"- item

    > quoted text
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
        (MdBlockquote
          ">"
          " "
          (MdParagraph
            (MdText
              "quoted"
              " "
              "text")))))
    "\n"))"#
  );
}

// Multiple blank-separated continuation paragraphs all nest inside list item
#[test]
fn parse_body_should_produce_multiple_continuation_paragraphs_inside_bullet_list_item() {
  let tree = parse_body(
    r#"- item

    first paragraph

    second paragraph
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
            "first"
            " "
            "paragraph"))
        "\n"
        "\n"
        (MdPrefix
          " "
          " ")
        " "
        " "
        (MdParagraph
          (MdText
            "second"
            " "
            "paragraph"))))
    "\n"))"#
  );
}

// Blank line with trailing spaces does not break list item containment
#[test]
fn parse_body_should_produce_nested_list_inside_bullet_list_item_for_blank_line_with_trailing_spaces()
 {
  let tree = parse_body(
    r#"- item
   
  - child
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "item")
          "\n"
          (MdText
            " "
            " "
            " "))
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
                "child"))))))
    "\n"))"#
  );
}

// Two-space continuation line stays inside list item without blank line
#[test]
fn parse_body_should_produce_continuation_text_in_bullet_list_item_for_two_space_prefix() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- item
  continuation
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
            "item")
          "\n"
          (MdText
            " "
            " "
            "continuation"))))
    "\n"))"#
  );
}

// Extra-indented content stays in list item paragraph as indented text tokens
#[test]
fn parse_body_should_produce_indented_text_inside_bullet_list_item_for_extra_indentation() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- item
      extra indented paragraph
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
            "item")
          "\n"
          (MdText
            " "
            " "
            " "
            " "
            " "
            " "
            "extra"
            " "
            "indented"
            " "
            "paragraph"))))
    "\n"))"#
  );
}

/* ordered lists with blank lines */

// Blank line before continuation paragraph nests it inside ordered list item
#[test]
fn parse_body_should_produce_continuation_paragraph_inside_ordered_list_item_after_blank_line() {
  let tree = parse_body(
    r#"1. item 1

    continuation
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
    (MdOrderedList
      (MdOrderedListItem
        "1"
        "."
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "1"))
        "\n"
        "\n"
        (MdPrefix
          " "
          " "
          " ")
        " "
        (MdParagraph
          (MdText
            "continuation"))))
    "\n"))"#
  );
}

// Blank line before nested bullet list produces separate top-level paragraph (not nested in ordered list item)
#[test]
fn parse_body_should_produce_top_level_paragraph_for_bullet_list_after_blank_line_in_ordered_list_item()
 {
  let tree = parse_body(
    r#"1. parent

  - child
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
    (MdOrderedList
      (MdOrderedListItem
        "1"
        "."
        " "
        (MdParagraph
          (MdText
            "parent"))))
    "\n"
    "\n"
    (MdParagraph
      " "
      " "
      (MdBulletList
        (MdBulletListItem
          "-"
          " "
          (MdParagraph
            (MdText
              "child")))))
    "\n"))"#
  );
}

// Blank line between ordered list items keeps them in same MdOrderedList
#[test]
fn parse_body_should_produce_single_ordered_list_for_items_separated_by_blank_line() {
  let tree = parse_body(
    r#"1. item 1

2. item 2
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
    (MdOrderedList
      (MdOrderedListItem
        "1"
        "."
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "1")))
      "\n"
      "\n"
      (MdOrderedListItem
        "2"
        "."
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "2"))))
    "\n"))"#
  );
}

// Blank line before blockquote nests it inside ordered list item
#[test]
fn parse_body_should_produce_blockquote_inside_ordered_list_item_after_blank_line() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"1. item

    > quoted text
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
    (MdOrderedList
      (MdOrderedListItem
        "1"
        "."
        " "
        (MdParagraph
          (MdText
            "item"))
        "\n"
        "\n"
        (MdPrefix
          " "
          " "
          " ")
        " "
        (MdBlockquote
          ">"
          " "
          (MdParagraph
            (MdText
              "quoted"
              " "
              "text")))))
    "\n"))"#
  );
}

// Multiple blank-separated continuation paragraphs all nest inside ordered list item
#[test]
fn parse_body_should_produce_multiple_continuation_paragraphs_inside_ordered_list_item() {
  let tree = parse_body(
    r#"1. item

    first paragraph

    second paragraph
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
    (MdOrderedList
      (MdOrderedListItem
        "1"
        "."
        " "
        (MdParagraph
          (MdText
            "item"))
        "\n"
        "\n"
        (MdPrefix
          " "
          " "
          " ")
        " "
        (MdParagraph
          (MdText
            "first"
            " "
            "paragraph"))
        "\n"
        "\n"
        (MdPrefix
          " "
          " "
          " ")
        " "
        (MdParagraph
          (MdText
            "second"
            " "
            "paragraph"))))
    "\n"))"#
  );
}
