use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;

/* links */

// Link produces MdLink node
#[test]
fn parse_body_should_produce_link_node_for_bracket_paren_syntax() {
  let tree = parse_body(
    r#"[text](url)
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
      (MdLink
        "["
        (MdText
          "text")
        "]"
        "("
        (MdText
          "url")
        ")"))
    "\n"))"#
  );
}

// Special characters in link URL are preserved as plain text tokens
#[test]
fn parse_body_should_preserve_special_chars_in_link_url() {
  let tree = parse_body(
    r#"[text](https://example.com/path_with_underscore?q=a&b=c)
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
    "\n"))"#
  );
}

// Backslash in link URL is not treated as escape sequence
#[test]
fn parse_body_should_not_treat_backslash_as_escape_in_link_url() {
  let tree = parse_body(
    r"[text](https://example.com/path\file)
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
    "\n"))"#
  );
}

// Asterisks in link URL do not trigger bold/italic
#[test]
fn parse_body_should_not_produce_emphasis_for_asterisks_in_link_url() {
  let tree = parse_body(
    r"[text](https://example.com/*glob*)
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
    "\n"))"#
  );
}

// Link with title produces MdLink with title tokens
#[test]
fn parse_body_should_produce_link_node_with_title() {
  let tree = parse_body(
    r#"[text](url "tooltip")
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
    "\n"))"#
  );
}

// Link with inline code as link text produces MdLink
#[test]
fn parse_body_should_produce_link_for_inline_code_as_link_text() {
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
fn parse_body_should_produce_link_with_bold_text() {
  let tree = parse_body(
    "[**bold text**](./link)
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
    "\n"))"#
  );
}

// Italic text inside a link
#[test]
fn parse_body_should_produce_link_with_italic_text() {
  let tree = parse_body(
    "[*italic text*](./link)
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
    "\n"))"#
  );
}

// Strikethrough inside a link
#[test]
fn parse_body_should_produce_link_with_strikethrough_text() {
  let tree = parse_body(
    "[~~struck~~](./link)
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
    "\n"))"#
  );
}

// Mixed inline elements inside a link
#[test]
fn parse_body_should_produce_link_with_mixed_inline_elements() {
  let tree = parse_body(
    "[**bold** and *italic*](./link)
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
    "\n"))"#
  );
}

// Unclosed bold inside link text emits UnclosedBold diagnostic
#[test]
fn parse_body_should_emit_unclosed_bold_diagnostic_for_unclosed_bold_in_link_text() {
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

/* media */

// Media embed produces MdMedia node
#[test]
fn parse_body_should_produce_media_node_for_bang_bracket_paren_syntax() {
  let tree = parse_body(
    r#"![alt](image.png)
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
    "\n"))"#
  );
}

// Media embed with title produces MdMedia with title tokens
#[test]
fn parse_body_should_produce_media_node_with_title() {
  let tree = parse_body(
    r#"![alt](image.png "A caption")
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
    "\n"))"#
  );
}
