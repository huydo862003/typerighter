use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;
use expect_test::expect;

// Parses bold text
#[test]
fn parse_bold_simple() {
  let tree = parse_body(
    r#"**bold**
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
                "bold")
              "**"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses italic text
#[test]
fn parse_italic_simple() {
  let tree = parse_body(
    r#"*italic*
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
            (MdItalic
              "*"
              (MdText
                "italic")
              "*"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses bold italic text
#[test]
fn parse_bold_italic_simple() {
  let tree = parse_body(
    r#"***bold italic***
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
            (MdBoldItalic
              "***"
              (MdText
                "bold"
                " "
                "italic")
              "***"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses strikethrough text
#[test]
fn parse_strikethrough_simple() {
  let tree = parse_body(
    r#"~~struck~~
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
            (MdStrikethrough
              "~~"
              (MdText
                "struck")
              "~~"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses inline code
#[test]
fn parse_inline_code_simple() {
  let tree = parse_body(
    r#"`code`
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
            (InlineCode
              "`code`"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Inline code with braces should not produce range indicator diagnostics
#[test]
fn parse_inline_code_with_braces_object() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"`{ a: b }`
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
            (InlineCode
              "`{ a: b }`"))
          "\n"))"#]]
  .assert_eq(&tree);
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

// Parses a paragraph with italic and link
#[test]
fn parse_paragraph_with_inline() {
  let tree = parse_body(
    r#"Hello *world* and [link](url)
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses bold in paragraph
#[test]
fn parse_bold_in_paragraph() {
  let tree = parse_body(
    r#"Hello **world**!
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
              "Hello"
              " ")
            (MdBold
              "**"
              (MdText
                "world")
              "**")
            (MdText
              "!"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses italic in heading
#[test]
fn parse_italic_in_heading() {
  let tree = parse_body(
    r#"# *emphasis* title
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
            (MdItalic
              "*"
              (MdText
                "emphasis")
              "*")
            (MdText
              " "
              "title"))
          "\n"))"##]]
  .assert_eq(&tree);
}

// Parses strikethrough in heading
#[test]
fn parse_heading_with_strikethrough() {
  let tree = parse_body(
    r#"# ~~old~~ new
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
            (MdStrikethrough
              "~~"
              (MdText
                "old")
              "~~")
            (MdText
              " "
              "new"))
          "\n"))"##]]
  .assert_eq(&tree);
}

// Parses link in blockquote
#[test]
fn parse_blockquote_with_link() {
  let tree = parse_body(
    r#"> see [here](url)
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses strikethrough in blockquote
#[test]
fn parse_strikethrough_in_blockquote() {
  let tree = parse_body(
    r#"> ~~removed~~ text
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
              (MdStrikethrough
                "~~"
                (MdText
                  "removed")
                "~~")
              (MdText
                " "
                "text")))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses bold in list item
#[test]
fn parse_list_with_bold() {
  let tree = parse_body(
    r#"- **bold item**
- normal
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses link in list item
#[test]
fn parse_link_in_list_item() {
  let tree = parse_body(
    r#"- see [here](url) for info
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses media in paragraph
#[test]
fn parse_media_in_paragraph() {
  let tree = parse_body(
    r#"See ![photo](img.png) here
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses nested bold inside italic
#[test]
fn parse_nested_bold_in_italic() {
  // Known limitation: nested bold-in-italic produces an unclosed italic diagnostic
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"*hello **world***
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
                  "\n"))))))"#]]
  .assert_eq(&tree);
}

// Parses interpolation in paragraph
#[test]
fn parse_interpolation_in_paragraph() {
  let tree = parse_body(
    r#"hello ${name} world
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
              " ")
            (InterpFragment
              "${"
              (IdentLit
                "name")
              "}")
            (MdText
              " "
              "world"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses inline math
#[test]
fn parse_inline_math_simple() {
  let tree = parse_body(
    r#"the formula $E=mc^2$ is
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
              "the"
              " "
              "formula"
              " ")
            (InlineMath
              "$E=mc^2$")
            (MdText
              " "
              "is"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses bold and italic in one paragraph
#[test]
fn parse_bold_and_italic_mixed() {
  let tree = parse_body(
    r#"**bold** and *italic* text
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses bold and strikethrough in one paragraph
#[test]
fn parse_bold_then_strikethrough() {
  let tree = parse_body(
    r#"**bold** ~~struck~~ end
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses ordered list with links
#[test]
fn parse_ordered_list_with_links() {
  let tree = parse_body(
    r#"1. [first](a)
2. [second](b)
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses multiple links in paragraph
#[test]
fn parse_multiple_links_in_paragraph() {
  let tree = parse_body(
    r#"[a](x) and [b](y) and [c](z)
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
          "\n"))"#]]
  .assert_eq(&tree);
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
