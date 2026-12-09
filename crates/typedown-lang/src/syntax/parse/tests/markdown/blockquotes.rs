use super::{parse_body, parse_body_with_diagnostics};

/* basic blockquotes */

// Blockquote produces MdBlockquote node
#[test]
fn parse_body_should_produce_blockquote_for_gt_prefix_line() {
  let tree = parse_body(
    r#"> quoted text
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
    (MdBlockquote
      ">"
      " "
      (MdParagraph
        (MdText
          "quoted"
          " "
          "text")))
    "\n"))"#
  );
}

// Two consecutive `>` lines form a single blockquote
#[test]
fn parse_body_should_produce_single_blockquote_for_consecutive_gt_lines() {
  let tree = parse_body(
    r#"> line one
> line two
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
    (MdBlockquote
      ">"
      " "
      (MdParagraph
        (MdText
          "line"
          " "
          "one")
        "\n"
        (MdText
          ">"
          " "
          "line"
          " "
          "two")))
    "\n"))"#
  );
}

// Blockquote ends on truly empty line (no `>`)
#[test]
fn parse_body_should_end_blockquote_on_empty_line_without_gt() {
  let tree = parse_body(
    r#"> first

second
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
    (MdBlockquote
      ">"
      " "
      (MdParagraph
        (MdText
          "first")))
    "\n"
    "\n"
    (MdParagraph
      (MdText
        "second"))
    "\n"))"#
  );
}

/* bare `>` blank lines */

// Bare `>` on a blank line continues the blockquote and list item
#[test]
fn parse_body_should_continue_list_item_in_blockquote_with_bare_gt_blank_line() {
  let tree = parse_body(
    r#"> - item
>
>   continuation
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
    (MdBlockquote
      ">"
      " "
      (MdBulletList
        (MdBulletListItem
          "-"
          " "
          (MdParagraph
            (MdText
              "item"))
          "\n"
          (MdPrefix
            ">")
          "\n"
          (MdPrefix
            ">"
            " "
            " "
            " ")
          (MdParagraph
            (MdText
              "continuation")))))
    "\n"))"#
  );
}

// Multiple bare `>` blank lines in a row inside blockquote
#[test]
fn parse_body_should_produce_multiple_bare_gt_prefix_tokens_in_blockquote() {
  let tree = parse_body(
    r#"> first
>
>
> second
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
    (MdBlockquote
      ">"
      " "
      (MdParagraph
        (MdText
          "first"))
      "\n"
      (MdPrefix
        ">")
      "\n"
      (MdPrefix
        ">")
      "\n"
      (MdPrefix
        ">"
        " ")
      (MdParagraph
        (MdText
          "second")))
    "\n"))"#
  );
}

// Two paragraphs in blockquote separated by bare `>`
#[test]
fn parse_body_should_produce_two_paragraphs_in_blockquote_separated_by_bare_gt() {
  let tree = parse_body(
    r#"> first
>
> second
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
    (MdBlockquote
      ">"
      " "
      (MdParagraph
        (MdText
          "first"))
      "\n"
      (MdPrefix
        ">")
      "\n"
      (MdPrefix
        ">"
        " ")
      (MdParagraph
        (MdText
          "second")))
    "\n"))"#
  );
}

// List in blockquote with multiple bare `>` blank lines
#[test]
fn parse_body_should_continue_list_item_in_blockquote_with_multiple_bare_gt_blank_lines() {
  let tree = parse_body(
    r#"> - item
>
>
>   continuation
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
    (MdBlockquote
      ">"
      " "
      (MdBulletList
        (MdBulletListItem
          "-"
          " "
          (MdParagraph
            (MdText
              "item"))
          "\n"
          (MdPrefix
            ">")
          "\n"
          (MdPrefix
            ">")
          "\n"
          (MdPrefix
            ">"
            " "
            " "
            " ")
          (MdParagraph
            (MdText
              "continuation")))))
    "\n"))"#
  );
}

/* nested blockquotes */

// Nested blockquote with bare `>` blank line
#[test]
fn parse_body_should_produce_nested_blockquote_with_bare_gt_blank_line() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"> > inner
>
> > continued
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
    (MdBlockquote
      ">"
      " "
      (MdBlockquote
        ">"
        " "
        (MdParagraph
          (MdText
            "inner")))
      "\n"
      (MdPrefix
        ">")
      "\n"
      (MdPrefix
        ">"
        " ")
      (MdBlockquote
        ">"
        " "
        (MdParagraph
          (MdText
            "continued"))))
    "\n"))"#
  );
}

/* blockquotes in list items */

// Single-line blockquote in list item followed by blank line and top-level content
#[test]
fn parse_body_should_produce_blockquote_in_list_then_top_level_paragraph() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- Nodes are streamed.
  > Remark: avoid unnecessary memory usage?

**mmap for cache reads**: both files are memory-mapped.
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
            "Nodes"
            " "
            "are"
            " "
            "streamed"
            "."))
        "\n"
        (MdPrefix
          " "
          " ")
        (MdBlockquote
          ">"
          " "
          (MdParagraph
            (MdText
              "Remark"
              ":"
              " "
              "avoid"
              " "
              "unnecessary"
              " "
              "memory"
              " "
              "usage?")))))
    "\n"
    "\n"
    (MdParagraph
      (MdBold
        "**"
        (MdText
          "mmap"
          " "
          "for"
          " "
          "cache"
          " "
          "reads")
        "**")
      (MdText
        ":"
        " "
        "both"
        " "
        "files"
        " "
        "are"
        " "
        "memory"
        "-"
        "mapped"
        "."))
    "\n"))"#
  );
}

// Blockquote nested inside unordered list item
#[test]
fn parse_body_should_produce_blockquote_nested_in_bullet_list_item() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- aaaa
  > bbbb
- cccc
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
            "aaaa"))
        "\n"
        (MdPrefix
          " "
          " ")
        (MdBlockquote
          ">"
          " "
          (MdParagraph
            (MdText
              "bbbb"))))
      "\n"
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "cccc"))))
    "\n"))"#
  );
}

// Blockquote nested inside ordered list item
#[test]
fn parse_body_should_produce_blockquote_nested_in_ordered_list_item() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"1. aaaa
   > bbbb
2. cccc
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
            "aaaa"))
        "\n"
        (MdPrefix
          " "
          " "
          " ")
        (MdBlockquote
          ">"
          " "
          (MdParagraph
            (MdText
              "bbbb"))))
      "\n"
      (MdOrderedListItem
        "2"
        "."
        " "
        (MdParagraph
          (MdText
            "cccc"))))
    "\n"))"#
  );
}
