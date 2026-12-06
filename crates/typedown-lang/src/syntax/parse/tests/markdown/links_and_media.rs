use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;
use expect_test::expect;

// Parses a link
#[test]
fn parse_link_simple() {
  let tree = parse_body(
    r#"[text](url)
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
                "text")
              "]"
              "("
              (MdText
                "url")
              ")"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Special characters in link URL are preserved as plain text
#[test]
fn parse_link_url_with_special_chars() {
  let tree = parse_body(
    r#"[text](https://example.com/path_with_underscore?q=a&b=c)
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Backslash in link URL should not be treated as escape sequence
#[test]
fn parse_link_url_with_backslash() {
  let tree = parse_body(
    r"[text](https://example.com/path\file)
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Asterisks in link URL should not trigger bold/italic
#[test]
fn parse_link_url_with_asterisks() {
  let tree = parse_body(
    r"[text](https://example.com/*glob*)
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses a media embed
#[test]
fn parse_media_simple() {
  let tree = parse_body(
    r#"![alt](image.png)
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses a media embed with title (caption)
#[test]
fn parse_media_with_title() {
  let tree = parse_body(
    r#"![alt](image.png "A caption")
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses a link with title
#[test]
fn parse_link_with_title() {
  let tree = parse_body(
    r#"[text](url "tooltip")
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
          "\n"))"#]]
  .assert_eq(&tree);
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Italic text inside a link
#[test]
fn parse_link_with_italic_text() {
  let tree = parse_body(
    "[*italic text*](./link)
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Strikethrough inside a link
#[test]
fn parse_link_with_strikethrough_text() {
  let tree = parse_body(
    "[~~struck~~](./link)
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
          "\n"))"#]]
  .assert_eq(&tree);
}

// Mixed inline elements inside a link
#[test]
fn parse_link_with_mixed_inline() {
  let tree = parse_body(
    "[**bold** and *italic*](./link)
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
          "\n"))"#]]
  .assert_eq(&tree);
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
