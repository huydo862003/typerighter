use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;

/* bullet lists */

// Bullet list with dash markers produces MdBulletList node
#[test]
fn parse_body_should_produce_bullet_list_for_dash_marker_items() {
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

// Bullet list with star markers produces MdBulletList node
#[test]
fn parse_body_should_produce_bullet_list_for_star_marker_items() {
  let tree = parse_body(
    r#"* item 1
* item 2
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
    "\n"))"#
  );
}

// Bullet list with plus markers produces MdBulletList node
#[test]
fn parse_body_should_produce_bullet_list_for_plus_marker_items() {
  let tree = parse_body(
    r#"+ item 1
+ item 2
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
    "\n"))"#
  );
}

/* task lists */

// Task list with unchecked and checked items produces MdTaskListItem nodes
#[test]
fn parse_body_should_produce_task_list_items_for_checkbox_markers() {
  let tree = parse_body(
    r#"- [ ] unchecked
- [x] checked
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
    "\n"))"#
  );
}

// Bullet list mixed with task list produces both MdBulletListItem and MdTaskListItem
#[test]
fn parse_body_should_produce_mixed_bullet_and_task_list_items() {
  let tree = parse_body(
    r#"- plain item
- [ ] task item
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
    "\n"))"#
  );
}

/* ordered lists */

// Ordered list produces MdOrderedList node
#[test]
fn parse_body_should_produce_ordered_list_for_numbered_items() {
  let tree = parse_body(
    r#"1. first
2. second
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
    "\n"))"#
  );
}

// Ordered list with two-digit marker uses correct indentation for continuation
#[test]
fn parse_body_should_produce_ordered_list_with_two_digit_marker_and_correct_continuation() {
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

/* nested lists */

// Nested bullet list inside bullet list produces two MdBulletList nodes
#[test]
fn parse_body_should_produce_nested_bullet_lists_for_indented_items() {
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

// Ordered list nested inside bullet list produces both MdBulletList and MdOrderedList
#[test]
fn parse_body_should_produce_ordered_list_nested_in_bullet_list() {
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

// Bullet list nested inside ordered list produces both MdOrderedList and MdBulletList
#[test]
fn parse_body_should_produce_bullet_list_nested_in_ordered_list() {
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

// Three-level nesting: bullet > ordered > bullet
#[test]
fn parse_body_should_produce_three_level_nested_list() {
  let tree = parse_body(
    r#"- level one
 1. level two
  - level three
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
    "\n"))"#
  );
}

// Ordered list nested inside task list item
#[test]
fn parse_body_should_produce_ordered_list_nested_in_task_list() {
  let tree = parse_body(
    r#"- [x] parent task
 1. substep one
 2. substep two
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
    "\n"))"#
  );
}

// Deep nesting exits correctly back to outer level
#[test]
fn parse_body_should_exit_deep_nesting_back_to_outer_level() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"- level 1
  - level 2
    - level 3
- back to 1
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
    "\n"))"#
  );
  assert!(diagnostics.is_empty());
}

/* sibling detection */

// Nested list siblings with 2-space indent produce 4 items total
#[test]
fn parse_body_should_produce_correct_sibling_count_for_nested_bullet_list() {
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

// Nested ordered list siblings with 2-space indent produce 4 items total
#[test]
fn parse_body_should_produce_correct_sibling_count_for_nested_ordered_list() {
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

// Ambiguous dedent: second child at less indent than first is not a sibling
#[test]
fn parse_body_should_not_treat_dedented_item_as_sibling_of_deeper_item() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"- outer
    - first (4 spaces)
  - second (2 spaces)
"#,
  );
  // "second" should NOT be a sibling of "first" since it dedented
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

/* arrow as text */

// `->` at line start is treated as text, not a list bullet
#[test]
fn parse_body_should_not_produce_list_item_for_arrow_at_line_start() {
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

// `->` inside a list context does not emit missing-space diagnostic
#[test]
fn parse_body_should_not_emit_missing_space_for_arrow_inside_list() {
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
