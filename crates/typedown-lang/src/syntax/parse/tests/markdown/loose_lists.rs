use super::{parse_body, parse_body_with_diagnostics};
use expect_test::expect;

// Loose list: blank line between items keeps items in same list
#[test]
fn parse_bullet_list_blank_line_between_items() {
  let tree = parse_body(
    r#"- item 1

- item 2
"#,
  );
  // Both items should be in the same MdBulletList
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

// Loose list item: blank line before continuation paragraph should nest inside li
#[test]
fn parse_bullet_list_blank_line_before_continuation() {
  let tree = parse_body(
    r#"- item 1

    continuation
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Loose list item: blank line before nested list should nest inside li
#[test]
fn parse_bullet_list_blank_line_before_nested_list() {
  let tree = parse_body(
    r#"- parent

  - child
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Loose list item: blank line before blockquote should nest inside li
#[test]
fn parse_bullet_list_blank_line_before_blockquote() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"- item

    > quoted text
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Ordered list: blank line before continuation paragraph should nest inside li
#[test]
fn parse_ordered_list_blank_line_before_continuation() {
  let tree = parse_body(
    r#"1. item 1

    continuation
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Ordered list: blank line before nested bullet list should nest inside li
#[test]
fn parse_ordered_list_blank_line_before_nested_list() {
  let tree = parse_body(
    r#"1. parent

  - child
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Ordered list: blank line between items keeps items in same list
#[test]
fn parse_ordered_list_blank_line_between_items() {
  let tree = parse_body(
    r#"1. item 1

2. item 2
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Ordered list: blank line before blockquote should nest inside li
#[test]
fn parse_ordered_list_blank_line_before_blockquote() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"1. item

    > quoted text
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Blank line with trailing spaces should not break list item containment
#[test]
fn parse_bullet_list_blank_line_with_spaces() {
  let tree = parse_body(
    r#"- item
   
  - child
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
          "\n"))"#]]
  .assert_eq(&tree);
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
                  "item")
                "\n"
                (MdText
                  " "
                  " "
                  "continuation"))))
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}
