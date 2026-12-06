use super::{parse_body, parse_body_with_diagnostics};
use expect_test::expect;

// Parses a blockquote
#[test]
fn parse_blockquote_simple() {
  let tree = parse_body(
    r#"> quoted text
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
                "quoted"
                " "
                "text")))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Two consecutive `>` lines form a single blockquote
#[test]
fn parse_blockquote_multiline() {
  let tree = parse_body(
    r#"> line one
> line two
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Blockquote ends on truly empty line (no `>`)
#[test]
fn parse_blockquote_ends_on_empty_line() {
  let tree = parse_body(
    r#"> first

second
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
                "first")))
          "\n"
          "\n"
          (MdParagraph
            (MdText
              "second"))
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}
