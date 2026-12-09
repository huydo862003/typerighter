use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;

/* paragraphs */

// Single-line paragraph produces MdParagraph node
#[test]
fn parse_body_should_produce_paragraph_for_single_line_text() {
  let tree = parse_body(
    r#"hello world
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
    (MdParagraph
      (MdText
        "hello"
        " "
        "world"))
    "\n"))"#
  );
}

// Paragraph with nested list produces MdParagraph containing MdBulletList
#[test]
fn parse_body_should_produce_paragraph_with_nested_list() {
  let tree = parse_body(
    r#"this is a paragraph with nested list:
  - list item 1
  - list item 2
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
    (MdParagraph
      (MdText
        "this"
        " "
        "is"
        " "
        "a"
        " "
        "paragraph"
        " "
        "with"
        " "
        "nested"
        " "
        "list"
        ":")
      "\n"
      " "
      " "
      (MdBulletList
        (MdBulletListItem
          "-"
          " "
          (MdParagraph
            (MdText
              "list"
              " "
              "item"
              " "
              "1")))
        "\n"
        (MdPrefix
          " "
          " ")
        (MdBulletListItem
          "-"
          " "
          (MdParagraph
            (MdText
              "list"
              " "
              "item"
              " "
              "2")))))
    "\n"))"#
  );
}

// Bold followed by dash-space remains a paragraph, not a bullet list
#[test]
fn parse_body_should_produce_paragraph_not_list_for_bold_then_dash() {
  let tree = parse_body(
    r#"**title** - content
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
    (MdParagraph
      (MdBold
        "**"
        (MdText
          "title")
        "**")
      (MdText
        " "
        "-"
        " "
        "content"))
    "\n"))"#
  );
}

// Multiple paragraphs separated by blank line produce separate MdParagraph nodes
#[test]
fn parse_body_should_produce_multiple_paragraphs_for_blank_separated_text() {
  let tree = parse_body(
    r#"First paragraph.

Second paragraph.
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
    (MdParagraph
      (MdText
        "First"
        " "
        "paragraph"
        "."))
    "\n"
    "\n"
    (MdParagraph
      (MdText
        "Second"
        " "
        "paragraph"
        "."))
    "\n"))"#
  );
}

/* code blocks */

// Fenced code block produces CodeBlock node
#[test]
fn parse_body_should_produce_code_block_for_fenced_code() {
  let tree = parse_body(
    r#"```
code
```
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
    (CodeBlock
      "```\ncode\n```")
    "\n"))"#
  );
}

// Code blocks with line range indicators parse without diagnostics
#[test]
fn parse_body_should_produce_code_blocks_with_line_range_indicators_without_diagnostics() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"```js{1,3,5-8}
code
```

```json{2,5}
{
  "sub": "user-id",
  "exp": 1720000000,
  "iat": 1719996400,
  "scope": "read write"
}
```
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
    (CodeBlock
      "```js{1,3,5-8}\ncode\n```")
    "\n"
    "\n"
    (CodeBlock
      "```json{2,5}\n{\n  \"sub\": \"user-id\",\n  \"exp\": 1720000000,\n  \"iat\": 1719996400,\n  \"scope\": \"read write\"\n}\n```")
    "\n"))"#
  );
  assert_eq!(
    diagnostics,
    &[] as &[TdDiagnostic],
    "expected no diagnostics"
  );
}

/* empty and blank bodies */

// Empty body produces empty MdBody node
#[test]
fn parse_body_should_produce_empty_md_body_for_empty_input() {
  let tree = parse_body("");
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
  (MdBody))"#
  );
}

// Body with only blank lines produces MdBody with newline tokens
#[test]
fn parse_body_should_produce_newline_tokens_for_blank_only_body() {
  let tree = parse_body(
    r"


",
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
    "\n"
    "\n"
    "\n"))"#
  );
}

/* horizontal rules */

// Dashes produce MdHorizontalRule node
#[test]
fn parse_body_should_produce_horizontal_rule_for_dashes() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r"---
",
  );
  assert!(
    tree.contains("MdHorizontalRule"),
    r"expected hr:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Stars produce MdHorizontalRule node
#[test]
fn parse_body_should_produce_horizontal_rule_for_stars() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r"***
",
  );
  assert!(
    tree.contains("MdHorizontalRule"),
    r"expected hr:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Underscores produce MdHorizontalRule node
#[test]
fn parse_body_should_produce_horizontal_rule_for_underscores() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r"___
",
  );
  assert!(
    tree.contains("MdHorizontalRule"),
    r"expected hr:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Dashes followed by text do not produce MdHorizontalRule
#[test]
fn parse_body_should_not_produce_horizontal_rule_when_dashes_followed_by_text() {
  let (tree, _) = parse_body_with_diagnostics(
    "--- some text
",
  );
  assert!(
    !tree.contains("MdHorizontalRule"),
    r"should not be hr:
{tree}"
  );
}

/* mixed block sequences */

// Heading, paragraph, heading sequence produces three separate nodes
#[test]
fn parse_body_should_produce_heading_paragraph_heading_sequence() {
  let tree = parse_body(
    r#"# One

text

# Two
"#,
  );
  assert_eq!(
    tree,
    r##"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdHeading
      "#"
      " "
      (MdText
        "One"))
    "\n"
    "\n"
    (MdParagraph
      (MdText
        "text"))
    "\n"
    "\n"
    (MdHeading
      "#"
      " "
      (MdText
        "Two"))
    "\n"))"##
  );
}

// Heading followed by paragraph and list produces three separate nodes
#[test]
fn parse_body_should_produce_heading_then_paragraph_then_list() {
  let tree = parse_body(
    r#"# Title

Some text.

- a
- b
"#,
  );
  assert_eq!(
    tree,
    r##"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdHeading
      "#"
      " "
      (MdText
        "Title"))
    "\n"
    "\n"
    (MdParagraph
      (MdText
        "Some"
        " "
        "text"
        "."))
    "\n"
    "\n"
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "a")))
      "\n"
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "b"))))
    "\n"))"##
  );
}

// Table followed by paragraph produces both nodes
#[test]
fn parse_body_should_produce_table_then_paragraph() {
  let tree = parse_body(
    r#"| h |
| - |
| c |

text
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
    (MdTable
      (MdTableHeaderRow
        "|"
        (MdTableCell
          " "
          (MdText
            "h"
            " "))
        "|")
      "\n"
      (MdTableSeparatorRow
        "|"
        " "
        "-"
        " "
        "|")
      "\n"
      (MdTableDataRow
        "|"
        (MdTableCell
          " "
          (MdText
            "c"
            " "))
        "|"))
    "\n"
    "\n"
    (MdParagraph
      (MdText
        "text"))
    "\n"))"#
  );
}

// Blockquote followed by bullet list produces both nodes
#[test]
fn parse_body_should_produce_blockquote_then_bullet_list() {
  let tree = parse_body(
    r#"> quoted

- listed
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
          "quoted")))
    "\n"
    "\n"
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "listed"))))
    "\n"))"#
  );
}

// Bullet list followed by heading produces both nodes
#[test]
fn parse_body_should_produce_bullet_list_then_heading() {
  let tree = parse_body(
    r#"- a
- b

# After
"#,
  );
  assert_eq!(
    tree,
    r##"(SourceFile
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
            "a")))
      "\n"
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "b"))))
    "\n"
    "\n"
    (MdHeading
      "#"
      " "
      (MdText
        "After"))
    "\n"))"##
  );
}

// Ordered list followed by unordered list produces both nodes
#[test]
fn parse_body_should_produce_ordered_then_unordered_list() {
  let tree = parse_body(
    r#"1. first
2. second

- bullet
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
            "first")))
      "\n"
      (MdOrderedListItem
        "2"
        "."
        " "
        (MdParagraph
          (MdText
            "second"))))
    "\n"
    "\n"
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "bullet"))))
    "\n"))"#
  );
}
