use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;
use expect_test::expect;

// Parses a single-line paragraph
#[test]
fn parse_paragraph_simple() {
  let tree = parse_body(
    r#"hello world
"#,
  );
  expect![[r#"
      (SourceFile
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses a paragraph with nested list
#[test]
fn parse_paragraph_with_nested_list() {
  let tree = parse_body(
    r#"this is a paragraph with nested list:
  - list item 1
  - list item 2
"#,
  );
  expect![[r#"
      (SourceFile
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Bold followed by dash-space should remain a paragraph, not become a bullet list
#[test]
fn parse_bold_then_dash_is_paragraph() {
  let tree = parse_body(
    r#"**title** - content
"#,
  );
  expect![[r#"
      (SourceFile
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
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_code_block_simple() {
  let tree = parse_body(
    r#"```
code
```
"#,
  );
  expect![[r#"
      (SourceFile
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Code block with line range indicator parses as CodeBlock
#[test]
fn parse_code_block_with_line_ranges() {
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
  expect![[r#"
      (SourceFile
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
          "\n"))"#]]
  .assert_eq(&tree);
  assert_eq!(
    diagnostics,
    &[] as &[TdDiagnostic],
    "expected no diagnostics"
  );
}

// Parses an empty body
#[test]
fn parse_body_empty() {
  let tree = parse_body("");
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody))"#]]
  .assert_eq(&tree);
}

// Parses a body with only blank lines
#[test]
fn parse_body_only_blank_lines() {
  let tree = parse_body(
    r"


",
  );
  expect![[r#"
      (SourceFile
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Horizontal rules
#[test]
fn parse_horizontal_rule_dashes() {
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

#[test]
fn parse_horizontal_rule_stars() {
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

#[test]
fn parse_horizontal_rule_underscores() {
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

#[test]
fn parse_not_horizontal_rule_with_text() {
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

// Parses multiple paragraphs
#[test]
fn parse_paragraph_multiple() {
  let tree = parse_body(
    r#"First paragraph.

Second paragraph.
"#,
  );
  expect![[r#"
      (SourceFile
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses heading, paragraph, heading sequence
#[test]
fn parse_heading_paragraph_heading() {
  let tree = parse_body(
    r#"# One

text

# Two
"#,
  );
  expect![[r##"
      (SourceFile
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
          "\n"))"##]]
  .assert_eq(&tree);
}

// Parses heading, paragraph, list sequence
#[test]
fn parse_heading_then_paragraph_then_list() {
  let tree = parse_body(
    r#"# Title

Some text.

- a
- b
"#,
  );
  expect![[r##"
      (SourceFile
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
          "\n"))"##]]
  .assert_eq(&tree);
}

// Parses table followed by paragraph
#[test]
fn parse_table_then_paragraph() {
  let tree = parse_body(
    r#"| h |
| - |
| c |

text
"#,
  );
  expect![[r#"
      (SourceFile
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses blockquote followed by bullet list
#[test]
fn parse_blockquote_then_list() {
  let tree = parse_body(
    r#"> quoted

- listed
"#,
  );
  expect![[r#"
      (SourceFile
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses bullet list followed by heading
#[test]
fn parse_list_then_heading() {
  let tree = parse_body(
    r#"- a
- b

# After
"#,
  );
  expect![[r##"
      (SourceFile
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
          "\n"))"##]]
  .assert_eq(&tree);
}

// Parses ordered list followed by unordered list
#[test]
fn parse_ordered_then_unordered() {
  let tree = parse_body(
    r#"1. first
2. second

- bullet
"#,
  );
  expect![[r#"
      (SourceFile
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
          "\n"))"#]]
  .assert_eq(&tree);
}
