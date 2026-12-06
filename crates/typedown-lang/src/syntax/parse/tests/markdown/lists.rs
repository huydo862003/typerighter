use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;
use expect_test::expect;

// Parses a bullet list with dash markers
#[test]
fn parse_bullet_list_dash() {
  let tree = parse_body(
    r#"- item 1
- item 2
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses a bullet list with star markers
#[test]
fn parse_bullet_list_star() {
  let tree = parse_body(
    r#"* item 1
* item 2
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses a bullet list with plus markers
#[test]
fn parse_bullet_list_plus() {
  let tree = parse_body(
    r#"+ item 1
+ item 2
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses a task list with unchecked and checked items
#[test]
fn parse_task_list_simple() {
  let tree = parse_body(
    r#"- [ ] unchecked
- [x] checked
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses a bullet list mixed with a task list item
#[test]
fn parse_task_list_mixed() {
  let tree = parse_body(
    r#"- plain item
- [ ] task item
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses an ordered list
#[test]
fn parse_ordered_list_simple() {
  let tree = parse_body(
    r#"1. first
2. second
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}
