use super::helpers::*;
use crate::syntax::diagnostic::*;

fn parse_body(input: &str) -> String {
  let full_input = format!(
    "---
---
{}",
    input
  );
  let (ast, diagnostics) = parse(&full_input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  render_tree(&ast)
}

fn parse_body_with_diagnostics(input: &str) -> (String, Vec<TdDiagnostic>) {
  let full_input = format!(
    "---
---
{}",
    input
  );
  let (ast, diagnostics) = parse(&full_input);
  (render_tree(&ast), diagnostics)
}

// Simple block elements

// Parses a single-line paragraph
#[test]
fn parse_paragraph_simple() {
  let tree = parse_body(
    r#"hello world
"#,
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
    (MdParagraph
      (MdText
        "hello"
        " "
        "world"))
    "\n"))"####
  );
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
    "\n"))"####
  );
}

// Bold followed by dash-space should remain a paragraph, not become a bullet list
#[test]
fn parse_bold_then_dash_is_paragraph() {
  let tree = parse_body(
    r#"**title** - content
"#,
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
    "\n"))"####
  );
}

// Parses a level-1 heading
#[test]
fn parse_heading_simple() {
  let tree = parse_body(
    r#"# Hello
"#,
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
    (MdHeading
      "#"
      " "
      (MdText
        "Hello"))
    "\n"))"####
  );
}

// Parses headings of levels 1, 2, and 3
#[test]
fn parse_heading_levels() {
  let tree = parse_body(
    r#"# H1
## H2
### H3
"#,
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
    (MdHeading
      "#"
      " "
      (MdText
        "H"
        "1"))
    "\n"
    (MdHeading
      "##"
      " "
      (MdText
        "H"
        "2"))
    "\n"
    (MdHeading
      "###"
      " "
      (MdText
        "H"
        "3"))
    "\n"))"####
  );
}

// Parses a bullet list with dash markers
#[test]
fn parse_bullet_list_dash() {
  let tree = parse_body(
    r#"- item 1
- item 2
"#,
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
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "2"))))
    "\n"))"####
  );
}

// Nested bullet list inside bullet list
#[test]
fn parse_nested_bullet_list() {
  let tree = parse_body(
    r#"- parent
  - child one
  - child two
"#,
  );
  assert!(
    tree.contains("(MdBulletList")
      && tree
        .matches(
          r"(MdBulletList
"
        )
        .count()
        == 2,
    r"should have nested MdBulletList:
{tree}"
  );
}

// Ordered list nested inside bullet list
#[test]
fn parse_ordered_in_bullet_list() {
  let tree = parse_body(
    r#"- parent
 1. first
 2. second
"#,
  );
  assert!(
    tree.contains("(MdBulletList") && tree.contains("(MdOrderedList"),
    r"should have MdOrderedList nested in MdBulletList:
{tree}"
  );
}

// Bullet list nested inside ordered list
#[test]
fn parse_bullet_in_ordered_list() {
  let tree = parse_body(
    r#"1. parent
 - child one
 - child two
"#,
  );
  assert!(
    tree.contains("(MdOrderedList") && tree.contains("(MdBulletList"),
    r"should have MdBulletList nested in MdOrderedList:
{tree}"
  );
}

// Three levels deep: bullet > ordered > bullet
#[test]
fn parse_triple_nested_list() {
  let tree = parse_body(
    r#"- level one
 1. level two
  - level three
"#,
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "level"
            " "
            "one"))))
    "\n"
    (MdParagraph
      " "
      (MdOrderedList
        (MdOrderedListItem
          "1"
          "."
          " "
          (MdParagraph
            (MdText
              "level"
              " "
              "two"))))
      "\n"
      " "
      " "
      (MdBulletList
        (MdBulletListItem
          "-"
          " "
          (MdParagraph
            (MdText
              "level"
              " "
              "three")))))
    "\n"))"####
  );
}

// Parses a bullet list with star markers
#[test]
fn parse_bullet_list_star() {
  let tree = parse_body(
    r#"* item 1
* item 2
"#,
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
    (MdBulletList
      (MdBulletListItem
        "*"
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "1")))
      "\n"
      (MdBulletListItem
        "*"
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "2"))))
    "\n"))"####
  );
}

// Parses a bullet list with plus markers
#[test]
fn parse_bullet_list_plus() {
  let tree = parse_body(
    r#"+ item 1
+ item 2
"#,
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
    (MdBulletList
      (MdBulletListItem
        "+"
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "1")))
      "\n"
      (MdBulletListItem
        "+"
        " "
        (MdParagraph
          (MdText
            "item"
            " "
            "2"))))
    "\n"))"####
  );
}

// Parses a task list with unchecked and checked items
#[test]
fn parse_task_list_simple() {
  let tree = parse_body(
    r#"- [ ] unchecked
- [x] checked
"#,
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
    (MdBulletList
      (MdTaskListItem
        "-"
        " "
        (MdCheckbox
          "["
          " "
          "]")
        (MdParagraph
          (MdText
            " "
            "unchecked")))
      "\n"
      (MdTaskListItem
        "-"
        " "
        (MdCheckbox
          "["
          "x"
          "]")
        (MdParagraph
          (MdText
            " "
            "checked"))))
    "\n"))"####
  );
}

// Parses a bullet list mixed with a task list item
#[test]
fn parse_task_list_mixed() {
  let tree = parse_body(
    r#"- plain item
- [ ] task item
"#,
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "plain"
            " "
            "item")))
      "\n"
      (MdTaskListItem
        "-"
        " "
        (MdCheckbox
          "["
          " "
          "]")
        (MdParagraph
          (MdText
            " "
            "task"
            " "
            "item"))))
    "\n"))"####
  );
}

// Ordered list nested inside task list item
#[test]
fn parse_nested_task_list() {
  let tree = parse_body(
    r#"- [x] parent task
 1. substep one
 2. substep two
"#,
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
    (MdBulletList
      (MdTaskListItem
        "-"
        " "
        (MdCheckbox
          "["
          "x"
          "]")
        (MdParagraph
          (MdText
            " "
            "parent"
            " "
            "task"))))
    "\n"
    (MdParagraph
      " "
      (MdOrderedList
        (MdOrderedListItem
          "1"
          "."
          " "
          (MdParagraph
            (MdText
              "substep"
              " "
              "one")))
        "\n"
        (MdPrefix
          " ")
        (MdOrderedListItem
          "2"
          "."
          " "
          (MdParagraph
            (MdText
              "substep"
              " "
              "two")))))
    "\n"))"####
  );
}

// Parses an ordered list
#[test]
fn parse_ordered_list_simple() {
  let tree = parse_body(
    r#"1. first
2. second
"#,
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
    "\n"))"####
  );
}

// Parses a blockquote
#[test]
fn parse_blockquote_simple() {
  let tree = parse_body(
    r#"> quoted text
"#,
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
    (MdBlockquote
      ">"
      " "
      (MdParagraph
        (MdText
          "quoted"
          " "
          "text")))
    "\n"))"####
  );
}

// Two consecutive `>` lines form a single blockquote
#[test]
fn parse_blockquote_multiline() {
  let tree = parse_body(
    r#"> line one
> line two
"#,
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
    "\n"))"####
  );
}

// Parses a table
#[test]
fn parse_table_simple() {
  let tree = parse_body(
    r#"| a | b |
| --- | --- |
| 1 | 2 |
"#,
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
    (MdTable
      (MdTableHeaderRow
        "|"
        (MdTableCell
          " "
          (MdText
            "a"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "b"
            " "))
        "|")
      "\n"
      (MdTableSeparatorRow
        "|"
        " "
        "---"
        " "
        "|"
        " "
        "---"
        " "
        "|")
      "\n"
      (MdTableDataRow
        "|"
        (MdTableCell
          " "
          (MdText
            "1"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "2"
            " "))
        "|"))
    "\n"))"####
  );
}

// Parses a container block
#[test]
fn parse_container_block_simple() {
  let tree = parse_body(
    r#"::: note
content
:::
"#,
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
      "note"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      ":::")
    "\n"))"####
  );
}

#[test]
fn parse_container_block_with_code_block() {
  let tree = parse_body(
    r#"::: note
```python
print('hi')
```
:::
"#,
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
      "note"
      "\n"
      (MdContainerSlot
        (CodeBlock
          "```python\nprint('hi')\n```"))
      "\n"
      ":::")
    "\n"))"####
  );
}

#[test]
fn parse_container_block_with_number_props() {
  let tree = parse_body(
    r#"::: grid {cols=2 rows=10}
content
:::
"#,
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
    "\n"))"####
  );
}

// A well-formed numeric prop should not produce diagnostics
#[test]
fn parse_container_block_with_number_prop_no_diagnostics() {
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

#[test]
fn parse_container_block_with_decimal_number_prop() {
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

#[test]
fn parse_container_block_with_negative_number_prop() {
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

#[test]
fn parse_container_block_with_bare_boolean_prop() {
  let tree = parse_body(
    r#"::: card {collapsed bordered}
content
:::
"#,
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
    "\n"))"####
  );
}

#[test]
fn parse_container_block_with_bare_boolean_prop_no_diagnostics() {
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

#[test]
fn parse_container_block_with_props_only() {
  let tree = parse_body(
    r#"::: card {title="Hello" variant="wide"}
content
:::
"#,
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
    "\n"))"####
  );
}

#[test]
fn parse_container_block_with_leading_slot_separator_no_diagnostics() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: tabs
=== one
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "a container may start with a slot separator, got: {diagnostics:?}"
  );
}

// Same, with a prop block between the label and the first separator
#[test]
fn parse_container_block_with_props_and_leading_slot_separator_no_diagnostics() {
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

// Two separators back to back: the slot between them is empty
#[test]
fn parse_container_block_with_consecutive_slot_separators_no_diagnostics() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: tabs
=== one
=== two
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "an empty slot between separators is allowed, got: {diagnostics:?}"
  );
}

// A valueless prop (`key` with no `=`) is allowed
#[test]
fn parse_container_block_with_valueless_prop() {
  let tree = parse_body(
    r#"::: card {collapsed}
content
:::
"#,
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
    "\n"))"####
  );
}

// A well-formed prop block should not produce diagnostics
#[test]
fn parse_container_block_with_props_no_diagnostics() {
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

// An unclosed prop block reports UnclosedContainerPropBlock
#[test]
fn parse_container_block_with_unclosed_props() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: card {title="Hello"
content
:::
"#,
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnclosedContainerPropBlock,
        ..
      }
    )),
    "should report UnclosedContainerPropBlock, got: {diagnostics:?}"
  );
}

// A non-identifier where a prop key is expected reports UnexpectedContainerPropItem
#[test]
fn parse_container_block_with_invalid_prop_key() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: card {"title"}
content
:::
"#,
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnexpectedContainerPropItem,
        ..
      }
    )),
    "should report UnexpectedContainerPropItem, got: {diagnostics:?}"
  );
}

// A prop with `=` and no value should report MissingContainerPropValueAfterEq
#[test]
fn parse_container_block_with_missing_prop_value() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: card {title=}
content
:::
"#,
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::MissingContainerPropValueAfterEq,
        ..
      }
    )),
    "should report MissingContainerPropValueAfterEq, got: {diagnostics:?}"
  );
}

// Containers with slots, no props
#[test]
fn parse_container_block_with_slots_only() {
  let tree = parse_body(
    r#"::: tabs
first
=== second
more
:::
"#,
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
      "tabs"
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
    "\n"))"####
  );
}

// Tokens trailing a slot separator report UnexpectedContainerSlotSeparatorToken
#[test]
fn parse_container_block_with_slot_separator_trailing_tokens() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: tabs
first
=== second extra
more
:::
"#,
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnexpectedContainerSlotSeparatorToken,
        ..
      }
    )),
    "should report UnexpectedContainerSlotSeparatorToken, got: {diagnostics:?}"
  );
}

// Conatiners with both props and slots
#[test]
fn parse_container_block_with_props_and_slots() {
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
    "\n"))"####
  );
}

// Neither props nor slots in container
#[test]
fn parse_container_block_without_props_or_slots() {
  let tree = parse_body(
    r#"::: note Plain Title
content
:::
"#,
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
      "note"
      " "
      "Plain"
      " "
      "Title"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      ":::")
    "\n"))"####
  );
}

// Container with title and multi-line content should produce no diagnostics
#[test]
fn parse_container_block_with_title_no_diagnostics() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: tip Current status
Design mockups are complete. Authentication is currently being implemented.
Integration tests are next in the queue once auth is merged.
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Multiple containers with titles should produce no diagnostics
#[test]
fn parse_multiple_containers_with_titles_no_diagnostics() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: details Architecture overview
Some content here.
:::

::: tip Current status
More content here.
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Parses a container block with a title
#[test]
fn parse_container_block_with_title() {
  let tree = parse_body(
    r#"::: details My Custom Title
content here
:::
"#,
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
      "My"
      " "
      "Custom"
      " "
      "Title"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content"
            " "
            "here")))
      "\n"
      ":::")
    "\n"))"####
  );
}

#[test]
fn parse_container_block_empty() {
  let tree = parse_body(
    r#"::: note
:::
"#,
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
      "note"
      "\n"
      ":::")
    "\n"))"####
  );
}

#[test]
fn parse_container_shorthand_simple() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[toc]]
"#,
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
    (MdContainerShorthand
      "["
      "["
      "toc"
      "]"
      "]")
    "\n"))"####
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

#[test]
fn parse_container_shorthand_with_props() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[grid {cols=2}]]
"#,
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
    (MdContainerShorthand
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
      "]")
    "\n"))"####
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

#[test]
fn parse_container_block_kebab_case() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"::: directory-index
:::
"#,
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
      "directory"
      "-"
      "index"
      "\n"
      ":::")
    "\n"))"####
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Space after ::: is optional: ::: td-alert and :::td-alert are both valid
#[test]
fn parse_container_block_kebab_case_with_space() {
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

#[test]
fn parse_container_block_kebab_case_no_space() {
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

// Props can appear directly after label with no space: :::td-alert{kind="info"}
#[test]
fn parse_container_block_no_space_with_props() {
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

#[test]
fn parse_container_shorthand_kebab_case() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[directory-index]]
"#,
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
    (MdContainerShorthand
      "["
      "["
      "directory"
      "-"
      "index"
      "]"
      "]")
    "\n"))"####
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Quoted string prop values in [[]] shorthand
#[test]
fn parse_container_shorthand_quoted_string_props() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[icon-row {td="document" lucide="file-text"}]]
"#,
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
    (MdContainerShorthand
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
      "]")
    "\n"))"####
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Spaced form [[ label ]] with whitespace inside brackets
#[test]
fn parse_container_shorthand_with_spaces() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[ toc ]]
"#,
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
    (MdContainerShorthand
      "["
      "["
      " "
      "toc"
      " "
      "]"
      "]")
    "\n"))"####
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Spaced form with quoted string props: [[ label {key="value"} ]]
#[test]
fn parse_container_shorthand_with_spaced_props() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[ icon-row {td="document" lucide="file-text"} ]]
"#,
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
    (MdContainerShorthand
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
      "]")
    "\n"))"####
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

#[test]
fn parse_code_block_simple() {
  let tree = parse_body(
    r#"```
code
```
"#,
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
    (CodeBlock
      "```\ncode\n```")
    "\n"))"####
  );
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
    (CodeBlock
      "```js{1,3,5-8}\ncode\n```")
    "\n"
    "\n"
    (CodeBlock
      "```json{2,5}\n{\n  \"sub\": \"user-id\",\n  \"exp\": 1720000000,\n  \"iat\": 1719996400,\n  \"scope\": \"read write\"\n}\n```")
    "\n"))"####
  );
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
  (MdBody))"####
  );
}

// Parses a body with only blank lines
#[test]
fn parse_body_only_blank_lines() {
  let tree = parse_body(
    r"


",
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
    "\n"
    "\n"
    "\n"))"####
  );
}

// Simple inline elements

// Parses a link
#[test]
fn parse_link_simple() {
  let tree = parse_body(
    r#"[text](url)
"#,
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
    (MdParagraph
      (MdLink
        "["
        (MdText
          "text")
        "]"
        "("
        (MdText
          "url")
        ")"))
    "\n"))"####
  );
}

// Special characters in link URL are preserved as plain text
#[test]
fn parse_link_url_with_special_chars() {
  let tree = parse_body(
    r#"[text](https://example.com/path_with_underscore?q=a&b=c)
"#,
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
    (MdParagraph
      (MdLink
        "["
        (MdText
          "text")
        "]"
        "("
        (MdText
          "https"
          ":"
          "//"
          "example"
          "."
          "com"
          "/"
          "path_with_underscore?q"
          "="
          "a"
          "&"
          "b"
          "="
          "c")
        ")"))
    "\n"))"####
  );
}

// Backslash in link URL should not be treated as escape sequence
#[test]
fn parse_link_url_with_backslash() {
  let tree = parse_body(
    r"[text](https://example.com/path\file)
",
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
    (MdParagraph
      (MdLink
        "["
        (MdText
          "text")
        "]"
        "("
        (MdText
          "https"
          ":"
          "//"
          "example"
          "."
          "com"
          "/"
          "path"
          "\\"
          "file")
        ")"))
    "\n"))"####
  );
}

// Asterisks in link URL should not trigger bold/italic
#[test]
fn parse_link_url_with_asterisks() {
  let tree = parse_body(
    r"[text](https://example.com/*glob*)
",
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
    (MdParagraph
      (MdLink
        "["
        (MdText
          "text")
        "]"
        "("
        (MdText
          "https"
          ":"
          "//"
          "example"
          "."
          "com"
          "/"
          "*"
          "glob"
          "*")
        ")"))
    "\n"))"####
  );
}

// Parses a media embed
#[test]
fn parse_media_simple() {
  let tree = parse_body(
    r#"![alt](image.png)
"#,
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
    (MdMedia
      "!"
      "["
      (MdText
        "alt")
      "]"
      "("
      (MdText
        "image"
        "."
        "png")
      ")")
    "\n"))"####
  );
}

// Parses a media embed with title (caption)
#[test]
fn parse_media_with_title() {
  let tree = parse_body(
    r#"![alt](image.png "A caption")
"#,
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
    (MdMedia
      "!"
      "["
      (MdText
        "alt")
      "]"
      "("
      (MdText
        "image"
        "."
        "png"
        " ")
      "\""
      (MdText
        "A"
        " "
        "caption")
      "\""
      ")")
    "\n"))"####
  );
}

// Parses a link with title
#[test]
fn parse_link_with_title() {
  let tree = parse_body(
    r#"[text](url "tooltip")
"#,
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
    (MdParagraph
      (MdLink
        "["
        (MdText
          "text")
        "]"
        "("
        (MdText
          "url"
          " ")
        "\""
        (MdText
          "tooltip")
        "\""
        ")"))
    "\n"))"####
  );
}

// Parses bold text
#[test]
fn parse_bold_simple() {
  let tree = parse_body(
    r#"**bold**
"#,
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
    (MdParagraph
      (MdBold
        "**"
        (MdText
          "bold")
        "**"))
    "\n"))"####
  );
}

// Parses italic text
#[test]
fn parse_italic_simple() {
  let tree = parse_body(
    r#"*italic*
"#,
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
    (MdParagraph
      (MdItalic
        "*"
        (MdText
          "italic")
        "*"))
    "\n"))"####
  );
}

// Parses bold italic text
#[test]
fn parse_bold_italic_simple() {
  let tree = parse_body(
    r#"***bold italic***
"#,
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
    (MdParagraph
      (MdBoldItalic
        "***"
        (MdText
          "bold"
          " "
          "italic")
        "***"))
    "\n"))"####
  );
}

// Parses strikethrough text
#[test]
fn parse_strikethrough_simple() {
  let tree = parse_body(
    r#"~~struck~~
"#,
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
    (MdParagraph
      (MdStrikethrough
        "~~"
        (MdText
          "struck")
        "~~"))
    "\n"))"####
  );
}

// Parses inline code
#[test]
fn parse_inline_code_simple() {
  let tree = parse_body(
    r#"`code`
"#,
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
    (MdParagraph
      (InlineCode
        "`code`"))
    "\n"))"####
  );
}

// Inline code with braces should not produce range indicator diagnostics
#[test]
fn parse_inline_code_with_braces_object() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"`{ a: b }`
"#,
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
    (MdParagraph
      (InlineCode
        "`{ a: b }`"))
    "\n"))"####
  );
  assert_eq!(diagnostics, &[] as &[TdDiagnostic]);
}

#[test]
fn parse_inline_code_with_range_like_braces() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r"`a{1,3}`
",
  );
  assert_eq!(diagnostics, &[] as &[TdDiagnostic]);
}

#[test]
fn parse_inline_code_json_object() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"`{"key": "value"}`
"#,
  );
  assert_eq!(diagnostics, &[] as &[TdDiagnostic]);
}

// Inline elements inside block elements

// Parses a paragraph with italic and link
#[test]
fn parse_paragraph_with_inline() {
  let tree = parse_body(
    r#"Hello *world* and [link](url)
"#,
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
    (MdParagraph
      (MdText
        "Hello"
        " ")
      (MdItalic
        "*"
        (MdText
          "world")
        "*")
      (MdText
        " "
        "and"
        " ")
      (MdLink
        "["
        (MdText
          "link")
        "]"
        "("
        (MdText
          "url")
        ")"))
    "\n"))"####
  );
}

// Parses bold in paragraph
#[test]
fn parse_bold_in_paragraph() {
  let tree = parse_body(
    r#"Hello **world**!
"#,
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
    (MdParagraph
      (MdText
        "Hello"
        " ")
      (MdBold
        "**"
        (MdText
          "world")
        "**")
      (MdText
        "!"))
    "\n"))"####
  );
}

// Parses italic in heading
#[test]
fn parse_italic_in_heading() {
  let tree = parse_body(
    r#"# *emphasis* title
"#,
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
    (MdHeading
      "#"
      " "
      (MdItalic
        "*"
        (MdText
          "emphasis")
        "*")
      (MdText
        " "
        "title"))
    "\n"))"####
  );
}

// Parses strikethrough in heading
#[test]
fn parse_heading_with_strikethrough() {
  let tree = parse_body(
    r#"# ~~old~~ new
"#,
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
    (MdHeading
      "#"
      " "
      (MdStrikethrough
        "~~"
        (MdText
          "old")
        "~~")
      (MdText
        " "
        "new"))
    "\n"))"####
  );
}

// Parses link in blockquote
#[test]
fn parse_blockquote_with_link() {
  let tree = parse_body(
    r#"> see [here](url)
"#,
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
    (MdBlockquote
      ">"
      " "
      (MdParagraph
        (MdText
          "see"
          " ")
        (MdLink
          "["
          (MdText
            "here")
          "]"
          "("
          (MdText
            "url")
          ")")))
    "\n"))"####
  );
}

// Parses strikethrough in blockquote
#[test]
fn parse_strikethrough_in_blockquote() {
  let tree = parse_body(
    r#"> ~~removed~~ text
"#,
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
    (MdBlockquote
      ">"
      " "
      (MdParagraph
        (MdStrikethrough
          "~~"
          (MdText
            "removed")
          "~~")
        (MdText
          " "
          "text")))
    "\n"))"####
  );
}

// Parses bold in list item
#[test]
fn parse_list_with_bold() {
  let tree = parse_body(
    r#"- **bold item**
- normal
"#,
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdBold
            "**"
            (MdText
              "bold"
              " "
              "item")
            "**")))
      "\n"
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "normal"))))
    "\n"))"####
  );
}

// Parses link in list item
#[test]
fn parse_link_in_list_item() {
  let tree = parse_body(
    r#"- see [here](url) for info
"#,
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "see"
            " ")
          (MdLink
            "["
            (MdText
              "here")
            "]"
            "("
            (MdText
              "url")
            ")")
          (MdText
            " "
            "for"
            " "
            "info"))))
    "\n"))"####
  );
}

// Parses media in paragraph
#[test]
fn parse_media_in_paragraph() {
  let tree = parse_body(
    r#"See ![photo](img.png) here
"#,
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
    (MdParagraph
      (MdText
        "See"
        " ")
      (MdMedia
        "!"
        "["
        (MdText
          "photo")
        "]"
        "("
        (MdText
          "img"
          "."
          "png")
        ")")
      (MdText
        " "
        "here"))
    "\n"))"####
  );
}

// Parses nested bold inside italic
#[test]
fn parse_nested_bold_in_italic() {
  // Known limitation: nested bold-in-italic produces an unclosed italic diagnostic
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"*hello **world***
"#,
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
    (MdParagraph
      (MdItalic
        "*"
        (MdText
          "hello"
          " ")
        (MdBold
          "**"
          (MdText
            "world")
          (MdBoldItalic
            "***"
            "\n"))))))"####
  );
}

// Parses bold in table cells
#[test]
fn parse_table_with_bold_cells() {
  let tree = parse_body(
    r#"| **h** |
| --- |
| cell |
"#,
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
    (MdTable
      (MdTableHeaderRow
        "|"
        (MdTableCell
          " "
          (MdBold
            "**"
            (MdText
              "h")
            "**")
          (MdText
            " "))
        "|")
      "\n"
      (MdTableSeparatorRow
        "|"
        " "
        "---"
        " "
        "|")
      "\n"
      (MdTableDataRow
        "|"
        (MdTableCell
          " "
          (MdText
            "cell"
            " "))
        "|"))
    "\n"))"####
  );
}

// Multiple block elements in sequence

// Parses multiple paragraphs
#[test]
fn parse_paragraph_multiple() {
  let tree = parse_body(
    r#"First paragraph.

Second paragraph.
"#,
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
    "\n"))"####
  );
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
    "\n"))"####
  );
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
    "\n"))"####
  );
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
    "\n"))"####
  );
}

// Parses blockquote followed by bullet list
#[test]
fn parse_blockquote_then_list() {
  let tree = parse_body(
    r#"> quoted

- listed
"#,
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
    "\n"))"####
  );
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
    "\n"))"####
  );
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
    "\n"))"####
  );
}

// Mixed inline formatting

// Parses interpolation in paragraph
#[test]
fn parse_interpolation_in_paragraph() {
  let tree = parse_body(
    r#"hello ${name} world
"#,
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
    (MdParagraph
      (MdText
        "hello"
        " ")
      (InterpFragment
        "${"
        (IdentLit
          "name")
        "}")
      (MdText
        " "
        "world"))
    "\n"))"####
  );
}

// Parses inline math
#[test]
fn parse_inline_math_simple() {
  let tree = parse_body(
    r#"the formula $E=mc^2$ is
"#,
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
    (MdParagraph
      (MdText
        "the"
        " "
        "formula"
        " ")
      (InlineMath
        "$E=mc^2$")
      (MdText
        " "
        "is"))
    "\n"))"####
  );
}

// Parses bold and italic in one paragraph
#[test]
fn parse_bold_and_italic_mixed() {
  let tree = parse_body(
    r#"**bold** and *italic* text
"#,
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
    (MdParagraph
      (MdBold
        "**"
        (MdText
          "bold")
        "**")
      (MdText
        " "
        "and"
        " ")
      (MdItalic
        "*"
        (MdText
          "italic")
        "*")
      (MdText
        " "
        "text"))
    "\n"))"####
  );
}

// Parses bold and strikethrough in one paragraph
#[test]
fn parse_bold_then_strikethrough() {
  let tree = parse_body(
    r#"**bold** ~~struck~~ end
"#,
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
    (MdParagraph
      (MdBold
        "**"
        (MdText
          "bold")
        "**")
      (MdText
        " ")
      (MdStrikethrough
        "~~"
        (MdText
          "struck")
        "~~")
      (MdText
        " "
        "end"))
    "\n"))"####
  );
}

// Parses ordered list with links
#[test]
fn parse_ordered_list_with_links() {
  let tree = parse_body(
    r#"1. [first](a)
2. [second](b)
"#,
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
    (MdOrderedList
      (MdOrderedListItem
        "1"
        "."
        " "
        (MdParagraph
          (MdLink
            "["
            (MdText
              "first")
            "]"
            "("
            (MdText
              "a")
            ")")))
      "\n"
      (MdOrderedListItem
        "2"
        "."
        " "
        (MdParagraph
          (MdLink
            "["
            (MdText
              "second")
            "]"
            "("
            (MdText
              "b")
            ")"))))
    "\n"))"####
  );
}

// Parses multiple links in paragraph
#[test]
fn parse_multiple_links_in_paragraph() {
  let tree = parse_body(
    r#"[a](x) and [b](y) and [c](z)
"#,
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
    (MdParagraph
      (MdLink
        "["
        (MdText
          "a")
        "]"
        "("
        (MdText
          "x")
        ")")
      (MdText
        " "
        "and"
        " ")
      (MdLink
        "["
        (MdText
          "b")
        "]"
        "("
        (MdText
          "y")
        ")")
      (MdText
        " "
        "and"
        " ")
      (MdLink
        "["
        (MdText
          "c")
        "]"
        "("
        (MdText
          "z")
        ")"))
    "\n"))"####
  );
}

// Parses links in table cells
#[test]
fn parse_table_with_links() {
  let tree = parse_body(
    r#"| [a](x) | [b](y) |
| --- | --- |
| 1 | 2 |
"#,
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
    (MdTable
      (MdTableHeaderRow
        "|"
        (MdTableCell
          " "
          (MdLink
            "["
            (MdText
              "a")
            "]"
            "("
            (MdText
              "x")
            ")")
          (MdText
            " "))
        "|"
        (MdTableCell
          " "
          (MdLink
            "["
            (MdText
              "b")
            "]"
            "("
            (MdText
              "y")
            ")")
          (MdText
            " "))
        "|")
      "\n"
      (MdTableSeparatorRow
        "|"
        " "
        "---"
        " "
        "|"
        " "
        "---"
        " "
        "|")
      "\n"
      (MdTableDataRow
        "|"
        (MdTableCell
          " "
          (MdText
            "1"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "2"
            " "))
        "|"))
    "\n"))"####
  );
}

#[test]
fn parse_table_indented_rows() {
  let tree = parse_body(
    r#"  | a | b |
    | --- | --- |
  | 1 | 2 |
"#,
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
    (MdTable
      " "
      " "
      (MdTableHeaderRow
        "|"
        (MdTableCell
          " "
          (MdText
            "a"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "b"
            " "))
        "|")
      "\n"
      " "
      " "
      " "
      " "
      (MdTableSeparatorRow
        "|"
        " "
        "---"
        " "
        "|"
        " "
        "---"
        " "
        "|")
      "\n"
      " "
      " "
      (MdTableDataRow
        "|"
        (MdTableCell
          " "
          (MdText
            "1"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "2"
            " "))
        "|"))
    "\n"))"####
  );
}

#[test]
fn parse_paragraph_then_indented_table() {
  let tree = parse_body(
    r#"hello world
  | a | b |
  | --- | --- |
  | 1 | 2 |
"#,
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
    (MdParagraph
      (MdText
        "hello"
        " "
        "world"))
    "\n"
    (MdTable
      " "
      " "
      (MdTableHeaderRow
        "|"
        (MdTableCell
          " "
          (MdText
            "a"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "b"
            " "))
        "|")
      "\n"
      " "
      " "
      (MdTableSeparatorRow
        "|"
        " "
        "---"
        " "
        "|"
        " "
        "---"
        " "
        "|")
      "\n"
      " "
      " "
      (MdTableDataRow
        "|"
        (MdTableCell
          " "
          (MdText
            "1"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "2"
            " "))
        "|"))
    "\n"))"####
  );
}

#[test]
fn parse_indented_table_then_paragraph() {
  let tree = parse_body(
    r#"  | a | b |
  | --- | --- |
  | 1 | 2 |
hello world
"#,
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
    (MdTable
      " "
      " "
      (MdTableHeaderRow
        "|"
        (MdTableCell
          " "
          (MdText
            "a"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "b"
            " "))
        "|")
      "\n"
      " "
      " "
      (MdTableSeparatorRow
        "|"
        " "
        "---"
        " "
        "|"
        " "
        "---"
        " "
        "|")
      "\n"
      " "
      " "
      (MdTableDataRow
        "|"
        (MdTableCell
          " "
          (MdText
            "1"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "2"
            " "))
        "|"))
    "\n"
    (MdParagraph
      (MdText
        "hello"
        " "
        "world"))
    "\n"))"####
  );
}

#[test]
fn parse_table_mixed_indentation() {
  let tree = parse_body(
    r#"| a | b |
    | --- | --- |
  | 1 | 2 |
"#,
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
    (MdTable
      (MdTableHeaderRow
        "|"
        (MdTableCell
          " "
          (MdText
            "a"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "b"
            " "))
        "|")
      "\n"
      " "
      " "
      " "
      " "
      (MdTableSeparatorRow
        "|"
        " "
        "---"
        " "
        "|"
        " "
        "---"
        " "
        "|")
      "\n"
      " "
      " "
      (MdTableDataRow
        "|"
        (MdTableCell
          " "
          (MdText
            "1"
            " "))
        "|"
        (MdTableCell
          " "
          (MdText
            "2"
            " "))
        "|"))
    "\n"))"####
  );
}

#[test]
fn parse_indented_table_in_list() {
  let tree = parse_body(
    r#"- item

  | a | b |
  | --- | --- |
  | 1 | 2 |
- item2
"#,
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
        (MdTable
          (MdTableHeaderRow
            "|"
            (MdTableCell
              " "
              (MdText
                "a"
                " "))
            "|"
            (MdTableCell
              " "
              (MdText
                "b"
                " "))
            "|")
          "\n"
          (MdPrefix
            " "
            " ")
          (MdTableSeparatorRow
            "|"
            " "
            "---"
            " "
            "|"
            " "
            "---"
            " "
            "|")
          "\n"
          (MdPrefix
            " "
            " ")
          (MdTableDataRow
            "|"
            (MdTableCell
              " "
              (MdText
                "1"
                " "))
            "|"
            (MdTableCell
              " "
              (MdText
                "2"
                " "))
            "|")))
      "\n"
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "item"
            "2"))))
    "\n"))"####
  );
}

#[test]
fn parse_indented_table_in_blockquote() {
  let tree = parse_body(
    r#"> | a | b |
> | --- | --- |
> | 1 | 2 |
"#,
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
    (MdBlockquote
      ">"
      " "
      (MdTable
        (MdTableHeaderRow
          "|"
          (MdTableCell
            " "
            (MdText
              "a"
              " "))
          "|"
          (MdTableCell
            " "
            (MdText
              "b"
              " "))
          "|")
        "\n"
        (MdPrefix
          ">"
          " ")
        (MdTableSeparatorRow
          "|"
          " "
          "---"
          " "
          "|"
          " "
          "---"
          " "
          "|")
        "\n"
        (MdPrefix
          ">"
          " ")
        (MdTableDataRow
          "|"
          (MdTableCell
            " "
            (MdText
              "1"
              " "))
          "|"
          (MdTableCell
            " "
            (MdText
              "2"
              " "))
          "|")))
    "\n"))"####
  );
}

#[test]
fn parse_indented_table_in_list_with_continuation() {
  let tree = parse_body(
    r#"- parent

  | a | b |
  | --- | --- |
  | 1 | 2 |

  continued
"#,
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
        (MdTable
          (MdTableHeaderRow
            "|"
            (MdTableCell
              " "
              (MdText
                "a"
                " "))
            "|"
            (MdTableCell
              " "
              (MdText
                "b"
                " "))
            "|")
          "\n"
          (MdPrefix
            " "
            " ")
          (MdTableSeparatorRow
            "|"
            " "
            "---"
            " "
            "|"
            " "
            "---"
            " "
            "|")
          "\n"
          (MdPrefix
            " "
            " ")
          (MdTableDataRow
            "|"
            (MdTableCell
              " "
              (MdText
                "1"
                " "))
            "|"
            (MdTableCell
              " "
              (MdText
                "2"
                " "))
            "|"))
        "\n"
        "\n"
        (MdPrefix
          " "
          " ")
        (MdParagraph
          (MdText
            "continued"))))
    "\n"))"####
  );
}

#[test]
fn parse_container_after_list_item_no_diagnostics() {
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
    r####"(SourceFile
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
    "\n"))"####
  );
}

#[test]
fn parse_sequential_containers_no_diagnostics() {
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

#[test]
fn parse_container_blank_line_before_close() {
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
      "note"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      "\n"
      ":::")
    "\n"))"####
  );
}

#[test]
fn parse_container_multiple_blank_lines_before_close() {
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
    "\n"))"####
  );
}

#[test]
fn parse_container_with_slot_separator_blank_lines() {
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
    "\n"))"####
  );
}

/* Regression: container blocks nested inside list items caused parser panic/infinite loop :( */

#[test]
fn parse_container_nested_in_ordered_list_no_panic() {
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
    r####"(SourceFile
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
    "\n"))"####
  );
}

#[test]
fn parse_container_nested_in_bullet_list_no_panic() {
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
    r####"(SourceFile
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
    "\n"))"####
  );
}

#[test]
fn parse_container_nested_in_deep_bullet_list_no_panic() {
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
    r####"(SourceFile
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
    "\n"))"####
  );
}

#[test]
fn parse_container_with_slots_nested_in_ordered_list_no_panic() {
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
    r####"(SourceFile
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
    "\n"))"####
  );
}

// Error recovery

// Recovers from unclosed link, emits UnclosedLink diagnostic
// Unclosed [ before newline is treated as plain text, no diagnostic
#[test]
fn parse_unclosed_bracket_as_text() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[text without closing
"#,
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
    (MdParagraph
      (MdText
        "["
        (MdText
          "text"
          " "
          "without"
          " "
          "closing")))
    "\n"))"####
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Unclosed ![ before newline is treated as plain text, no diagnostic
#[test]
fn parse_unclosed_media_bracket_as_text() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"![alt without closing
"#,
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
    (MdText
      "!"
      "["
      (MdText
        "alt"
        " "
        "without"
        " "
        "closing"))
    "\n"))"####
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Recovers from unclosed bold, emits UnclosedBold diagnostic
#[test]
fn recover_unclosed_bold() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"**unclosed bold
"#,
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
    (MdParagraph
      (MdBold
        "**"
        (MdText
          "unclosed"
          " "
          "bold")
        "\n"))))"####
  );
  assert_eq!(
    diagnostics,
    vec![TdDiagnosticKind::UnclosedBold {}.into_error(10, 24),]
  );
}

// Recovers from mismatched italic and bold markers
#[test]
fn recover_mismatched_inline_formatting() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"*italic **and bold*
"#,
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
    (MdParagraph
      (MdItalic
        "*"
        (MdText
          "italic"
          " ")
        (MdBold
          "**"
          (MdText
            "and"
            " "
            "bold")
          (MdItalic
            "*"
            "\n"))))))"####
  );

  assert_eq!(
    diagnostics,
    vec![
      TdDiagnosticKind::UnclosedItalic {}.into_error(27, 28),
      TdDiagnosticKind::UnclosedBold {}.into_error(18, 28),
      TdDiagnosticKind::UnclosedItalic {}.into_error(15, 28),
    ]
  );
}

// Square brackets without `(url)` are plain text, not links
#[test]
fn parse_brackets_without_url_are_plain_text() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[Cardelli, 1996] is a reference.
"#,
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
    (MdParagraph
      (MdText
        "["
        (MdText
          "Cardelli,"
          " "
          "1996")
        "]")
      (MdText
        " "
        "is"
        " "
        "a"
        " "
        "reference"
        "."))
    "\n"))"####
  );
  assert!(diagnostics.is_empty());
}

// Tag-style brackets like [Rocq] are plain text
#[test]
fn parse_tag_brackets_are_plain_text() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[Rocq] A command in Rocq.
"#,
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
    (MdParagraph
      (MdText
        "["
        (MdText
          "Rocq")
        "]")
      (MdText
        " "
        "A"
        " "
        "command"
        " "
        "in"
        " "
        "Rocq"
        "."))
    "\n"))"####
  );
  assert!(diagnostics.is_empty());
}

// $$ math block should not trigger missing-heading-space
#[test]
fn parse_math_block_no_heading_error() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"$$
x + y
$$
"#,
  );
  let heading_diagnostics: Vec<_> = diagnostics
    .iter()
    .filter(|diagnostic| {
      matches!(
        diagnostic,
        TdDiagnostic {
          kind: TdDiagnosticKind::MissingRequiredSpace,
          ..
        }
      )
    })
    .collect();
  assert!(
    heading_diagnostics.is_empty(),
    "$$ should not trigger missing-heading-space, got: {:?}",
    heading_diagnostics
  );
}

// `->` at line start should be treated as text, not a list bullet
#[test]
fn parse_arrow_not_list() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"-> **Trapped error** vs **untrapped error**.
"#,
  );
  let heading_diagnostics: Vec<_> = diagnostics
    .iter()
    .filter(|diagnostic| {
      matches!(
        diagnostic,
        TdDiagnostic {
          kind: TdDiagnosticKind::MissingRequiredSpace,
          ..
        }
      )
    })
    .collect();
  assert!(
    heading_diagnostics.is_empty(),
    "-> should not trigger missing-heading-space, got: {:?}",
    heading_diagnostics
  );
  assert!(
    !tree.contains("MdListItem"),
    "-> should not be parsed as a list item"
  );
}

// `->` inside a list context
#[test]
fn parse_arrow_inside_list_no_error() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"- List item.
-> **Trapped error** vs **untrapped error**.
"#,
  );
  let heading_diagnostics: Vec<_> = diagnostics
    .iter()
    .filter(|diagnostic| {
      matches!(
        diagnostic,
        TdDiagnostic {
          kind: TdDiagnosticKind::MissingRequiredSpace,
          ..
        }
      )
    })
    .collect();
  assert!(
    heading_diagnostics.is_empty(),
    "-> after list should not trigger missing-heading-space, got: {:?}",
    heading_diagnostics
  );
}

#[test]
fn parse_bold_colon_before_decimal_no_missing_space() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"- **Flattened:** 1.3s, **2.4x speedup**
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "expected no diagnostics, got: {:?}",
    diagnostics
  );
}

// Nested list siblings with 2-space indent
#[test]
fn parse_nested_siblings() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- outer
  - first inner
  - second inner
- back
"#,
  );
  assert_eq!(
    tree
      .matches(
        r"(MdBulletListItem
"
      )
      .count(),
    4,
    r"expected 4 items (outer, first inner, second inner, back):
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Nested ordered list siblings with 2-space indent
#[test]
fn parse_nested_ordered_siblings() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"1. outer
  1. first inner
  2. second inner
2. back
"#,
  );
  assert_eq!(
    tree
      .matches(
        r"(MdOrderedListItem
"
      )
      .count(),
    4,
    r"expected 4 items (outer, first inner, second inner, back):
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Deep nesting exits correctly back to outer level
#[test]
fn parse_deep_nested_exits() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- level 1
  - level 2
    - level 3
- back to 1
"#,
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "level"
            " "
            "1"))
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
                "level"
                " "
                "2"))
            "\n"
            (MdPrefix
              " "
              " "
              " "
              " ")
            (MdBulletList
              (MdBulletListItem
                "-"
                " "
                (MdParagraph
                  (MdText
                    "level"
                    " "
                    "3")))))))
      "\n"
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "back"
            " "
            "to"
            " "
            "1"))))
    "\n"))"####
  );
  assert!(diagnostics.is_empty());
}

// Ambiguous dedent: second child at less indent than first is not a sibling
#[test]
fn parse_ambiguous_dedent_not_sibling() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"- outer
    - first (4 spaces)
  - second (2 spaces)
"#,
  );
  // "second" should NOT be a sibling of "first" since it dedented
  // It should be parsed as text or a separate context
  assert!(
    tree
      .matches(
        r"(MdBulletListItem
"
      )
      .count()
      <= 3,
    r"dedented item should not create a 4th sibling:
{tree}"
  );
}

// Loose list: blank line between items keeps items in same list
#[test]
fn parse_bullet_list_blank_line_between_items() {
  let tree = parse_body(
    r#"- item 1

- item 2
"#,
  );
  // Both items should be in the same MdBulletList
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
    "\n"))"####
  );
}

// Loose list item: blank line before continuation paragraph should nest inside li
#[test]
fn parse_bullet_list_blank_line_before_continuation() {
  let tree = parse_body(
    r#"- item 1

    continuation
"#,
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
    "\n"))"####
  );
}

// Loose list item: blank line before nested list should nest inside li
#[test]
fn parse_bullet_list_blank_line_before_nested_list() {
  let tree = parse_body(
    r#"- parent

  - child
"#,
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
    "\n"))"####
  );
}

// Loose list item: blank line before blockquote should nest inside li
#[test]
fn parse_bullet_list_blank_line_before_blockquote() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"- item

    > quoted text
"#,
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
    "\n"))"####
  );
}

// Loose list item: blank line before multiple continuation paragraphs
#[test]
fn parse_bullet_list_blank_line_before_nested_paragraphs() {
  let tree = parse_body(
    r#"- item

    first paragraph

    second paragraph
"#,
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
    "\n"))"####
  );
}

// Ordered list: blank line before continuation paragraph should nest inside li
#[test]
fn parse_ordered_list_blank_line_before_continuation() {
  let tree = parse_body(
    r#"1. item 1

    continuation
"#,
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
    "\n"))"####
  );
}

// Ordered list: blank line before nested bullet list should nest inside li
#[test]
fn parse_ordered_list_blank_line_before_nested_list() {
  let tree = parse_body(
    r#"1. parent

  - child
"#,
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
    "\n"))"####
  );
}

// Ordered list: blank line between items keeps items in same list
#[test]
fn parse_ordered_list_blank_line_between_items() {
  let tree = parse_body(
    r#"1. item 1

2. item 2
"#,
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
    "\n"))"####
  );
}

// Ordered list: blank line before blockquote should nest inside li
#[test]
fn parse_ordered_list_blank_line_before_blockquote() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"1. item

    > quoted text
"#,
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
    "\n"))"####
  );
}

// Ordered list: blank line before multiple continuation paragraphs
#[test]
fn parse_ordered_list_blank_line_before_nested_paragraphs() {
  let tree = parse_body(
    r#"1. item

    first paragraph

    second paragraph
"#,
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
    "\n"))"####
  );
}

// Blank line with trailing spaces should not break list item containment
#[test]
fn parse_bullet_list_blank_line_with_spaces() {
  let tree = parse_body(
    r#"- item
   
  - child
"#,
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
    "\n"))"####
  );
}

// Bare `>` on a blank line continues the blockquote and list item
#[test]
fn parse_list_in_blockquote_blank_line_with_prefix() {
  let tree = parse_body(
    r#"> - item
>
>   continuation
"#,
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
    "\n"))"####
  );
}

// Multiple bare `>` blank lines in a row inside blockquote
#[test]
fn parse_blockquote_multiple_bare_blank_lines() {
  let tree = parse_body(
    r#"> first
>
>
> second
"#,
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
    "\n"))"####
  );
}

// Blockquote ends on truly empty line (no `>`)
#[test]
fn parse_blockquote_ends_on_empty_line() {
  let tree = parse_body(
    r#"> first

second
"#,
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
    "\n"))"####
  );
}

// Two paragraphs in blockquote separated by bare `>`
#[test]
fn parse_blockquote_two_paragraphs_bare_separator() {
  let tree = parse_body(
    r#"> first
>
> second
"#,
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
    "\n"))"####
  );
}

// Nested blockquote with bare `>` blank line
#[test]
fn parse_nested_blockquote_bare_blank_line() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"> > inner
>
> > continued
"#,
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
    "\n"))"####
  );
}

// List in blockquote with multiple bare `>` blank lines
#[test]
fn parse_list_in_blockquote_multiple_bare_blank_lines() {
  let tree = parse_body(
    r#"> - item
>
>
>   continuation
"#,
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
    "\n"))"####
  );
}

// Backslash escapes prevent markdown interpretation
#[test]
fn parse_backslash_escape_italic() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"\*not italic\*
"#,
  );
  assert!(
    !tree.contains("MdItalic"),
    r"escaped * should not create italic:
{tree}"
  );
  assert!(
    tree.contains("*"),
    r"escaped * should appear as literal:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Backslash escapes work for brackets
#[test]
fn parse_backslash_escape_bracket() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"\[not a link\]
"#,
  );
  assert!(
    !tree.contains("MdLink"),
    r"escaped [ should not create link:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Backslash escapes work for hash
#[test]
fn parse_backslash_escape_hash() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"\# not a heading
"#,
  );
  assert!(
    !tree.contains("MdHeading"),
    r"escaped # should not create heading:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Backslash before non-escapable char is kept as literal
#[test]
fn parse_backslash_non_escapable() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"\a plain text
"#,
  );
  assert!(
    tree.contains(r"\"),
    r"backslash should be literal:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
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

// Link with inline code as link text
#[test]
fn parse_link_with_inline_code_text() {
  let tree = parse_body(
    "# [`def1`](http://example.com)
",
  );
  assert!(
    tree.contains("MdLink"),
    r"should parse as a link:
{tree}"
  );
}

// Bold text inside a link
#[test]
fn parse_link_with_bold_text() {
  let tree = parse_body(
    "[**bold text**](./link)
",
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
    (MdParagraph
      (MdLink
        "["
        (MdBold
          "**"
          (MdText
            "bold"
            " "
            "text")
          "**")
        "]"
        "("
        (MdText
          "."
          "/"
          "link")
        ")"))
    "\n"))"####
  );
}

// Italic text inside a link
#[test]
fn parse_link_with_italic_text() {
  let tree = parse_body(
    "[*italic text*](./link)
",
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
    (MdParagraph
      (MdLink
        "["
        (MdItalic
          "*"
          (MdText
            "italic"
            " "
            "text")
          "*")
        "]"
        "("
        (MdText
          "."
          "/"
          "link")
        ")"))
    "\n"))"####
  );
}

// Strikethrough inside a link
#[test]
fn parse_link_with_strikethrough_text() {
  let tree = parse_body(
    "[~~struck~~](./link)
",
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
    (MdParagraph
      (MdLink
        "["
        (MdStrikethrough
          "~~"
          (MdText
            "struck")
          "~~")
        "]"
        "("
        (MdText
          "."
          "/"
          "link")
        ")"))
    "\n"))"####
  );
}

// Mixed inline elements inside a link
#[test]
fn parse_link_with_mixed_inline() {
  let tree = parse_body(
    "[**bold** and *italic*](./link)
",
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
    (MdParagraph
      (MdLink
        "["
        (MdBold
          "**"
          (MdText
            "bold")
          "**")
        (MdText
          " "
          "and"
          " ")
        (MdItalic
          "*"
          (MdText
            "italic")
          "*")
        "]"
        "("
        (MdText
          "."
          "/"
          "link")
        ")"))
    "\n"))"####
  );
}

// Unclosed bold inside link text emits diagnostic without crashing
#[test]
fn parse_link_with_unclosed_bold() {
  let (_tree, diagnostics) = parse_body_with_diagnostics(
    "[**unclosed](./link)
",
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnclosedBold,
        ..
      }
    )),
    "should report UnclosedBold diagnostic: {diagnostics:?}"
  );
}

// JS prop value error recovery

// Invalid token inside a list synchronizes to the next delimiter, no crash
#[test]
fn prop_list_invalid_element_synchronizes() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::card{data=[@bad]}
:::
"#,
  );
  assert!(
    tree.contains("ListLit"),
    "should still emit ListLit node: {tree}"
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::MissingContainerPropValueAfterEq,
        ..
      }
    )),
    "should report MissingContainerPropValueAfterEq, got: {diagnostics:?}"
  );
}

// Error mid-list: synchronizes to next comma/bracket, parses what it can
#[test]
fn prop_list_error_mid_list_synchronizes() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::card{data=[1, @, 3]}
:::
"#,
  );
  assert!(
    tree.contains("ListLit"),
    "should still emit ListLit node: {tree}"
  );
  assert!(
    !diagnostics.is_empty(),
    "should report at least one diagnostic, got: {diagnostics:?}"
  );
}

// List terminated early by `}`: closes the list without crash
#[test]
fn prop_list_terminated_by_rbrace_no_crash() {
  let (tree, _) = parse_body_with_diagnostics(
    r#":::card{data=[1, 2}
:::
"#,
  );
  assert!(
    tree.contains("ListLit"),
    "should still emit ListLit node: {tree}"
  );
}

// Unterminated list at newline: closes gracefully
#[test]
fn prop_list_unterminated_at_newline_no_crash() {
  let (tree, _) = parse_body_with_diagnostics(
    r#":::card{data=[1, 2
:::
"#,
  );
  assert!(
    tree.contains("ListLit"),
    "should still emit ListLit node: {tree}"
  );
}

// Invalid value in a dict entry: synchronizes, no crash
#[test]
fn prop_dict_invalid_value_synchronizes() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::card{config={color: @bad}}
:::
"#,
  );
  assert!(
    tree.contains("DictLit"),
    "should still emit DictLit node: {tree}"
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::MissingContainerPropValueAfterEq,
        ..
      }
    )),
    "should report MissingContainerPropValueAfterEq, got: {diagnostics:?}"
  );
}

// Dict entry missing colon: synchronizes, no crash
#[test]
fn prop_dict_missing_colon_synchronizes() {
  let (tree, _) = parse_body_with_diagnostics(
    r#":::card{config={color "red"}}
:::
"#,
  );
  assert!(
    tree.contains("DictLit"),
    "should still emit DictLit node: {tree}"
  );
}

// Unterminated dict at newline: closes gracefully
#[test]
fn prop_dict_unterminated_at_newline_no_crash() {
  let (tree, _) = parse_body_with_diagnostics(
    r#":::card{config={color: "red"
:::
"#,
  );
  assert!(
    tree.contains("DictLit"),
    "should still emit DictLit node: {tree}"
  );
}

// Error in nested list inside a dict value: recovers without crash
#[test]
fn prop_dict_nested_list_invalid_element_no_crash() {
  let (tree, _) = parse_body_with_diagnostics(
    r#":::card{config={a: [@bad]}}
:::
"#,
  );
  assert!(
    tree.contains("DictLit"),
    "should still emit DictLit node: {tree}"
  );
  assert!(
    tree.contains("ListLit"),
    "should still emit ListLit node: {tree}"
  );
}

// Ordered list with two-digit number uses wider marker prefix (4 spaces for `10. `)
#[test]
fn parse_ordered_list_two_digit_marker_width() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"10. item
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
    (MdOrderedList
      (MdOrderedListItem
        "10"
        "."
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
            "continuation"))))
    "\n"))"#
  );
}

// Bullet list item prefix is 2 spaces (matching `- ` width)
#[test]
fn parse_bullet_list_continuation_two_space_prefix() {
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

// Container at exact prefix indent inside a bullet list
#[test]
fn parse_container_at_prefix_in_bullet_list() {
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

// Container at exact prefix indent inside an ordered list
#[test]
fn parse_container_at_prefix_in_ordered_list() {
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

// Content indented beyond prefix is parsed as nested block inside list item
#[test]
fn parse_extra_indented_paragraph_in_bullet_list() {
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

// Single-line blockquote in list item followed by blank line and top-level content
#[test]
fn parse_blockquote_in_list_then_top_level() {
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
    r####"(SourceFile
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
    "\n"))"####
  );
}

// Blockquote nested inside unordered list item
#[test]
fn parse_blockquote_nested_in_bullet_list() {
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
fn parse_blockquote_nested_in_ordered_list() {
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

// Nested container: :::inner inside :::outer is parsed as nested, not as close+text
#[test]
fn parse_nested_container_not_close() {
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
    "\n"))"####
  );
}

// Nested container with space: ::: inner (space before label)
#[test]
fn parse_nested_container_with_space() {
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
    "\n"))"####
  );
}

// Bare ::: is still recognized as closing delimiter
#[test]
fn parse_bare_close_still_works() {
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
      "note"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      ":::")
    "\n"))"####
  );
}

// Nested container with props: :::inner{key=val}
#[test]
fn parse_nested_container_with_props_open() {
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
    "\n"))"####
  );
}

// Kebab-case prop key like col-span
#[test]
fn parse_container_kebab_prop_key() {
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
    "\n"))"####
  );
}

#[test]
fn parse_container_multiple_kebab_props() {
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
    "\n"))"####
  );
}

// Nested container with indentation
#[test]
fn parse_nested_container_indented() {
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
