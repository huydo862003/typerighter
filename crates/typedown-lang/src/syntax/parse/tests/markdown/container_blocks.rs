use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;
use expect_test::expect;

// Parses a container block
#[test]
fn parse_container_block_simple() {
  let tree = parse_body(
    r#"::: note
content
:::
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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

// Neither props nor slots in container
#[test]
fn parse_container_block_without_props_or_slots() {
  let tree = parse_body(
    r#"::: note Plain Title
content
:::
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_container_block_empty() {
  let tree = parse_body(
    r#"::: note
:::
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
          (MdContainerBlock
            ":::"
            " "
            "note"
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_container_shorthand_simple() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[toc]]]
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
          (MdContainerShorthand
            "["
            "["
            "["
            "toc"
            "]"
            "]"
            "]")
          "\n"))"#]]
  .assert_eq(&tree);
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
          (MdContainerBlock
            ":::"
            " "
            "directory"
            "-"
            "index"
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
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

#[test]
fn parse_container_shorthand_kebab_case() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[directory-index]]]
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
          "\n"))"#]]
  .assert_eq(&tree);
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Spaced form [[[ label ]]] with whitespace inside brackets
#[test]
fn parse_container_shorthand_with_spaces() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[ toc ]]]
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
          "\n"))"#]]
  .assert_eq(&tree);
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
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
  expect![[r###"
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
          "\n"))"###]]
  .assert_eq(&tree);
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
  expect![[r####"
      (SourceFile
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
          "\n"))"####]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}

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
  expect![[r###"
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
          "\n"))"###]]
  .assert_eq(&tree);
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
  expect![[r###"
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
          "\n"))"###]]
  .assert_eq(&tree);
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
  expect![[r###"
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
          "\n"))"###]]
  .assert_eq(&tree);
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
  expect![[r###"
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
          "\n"))"###]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
