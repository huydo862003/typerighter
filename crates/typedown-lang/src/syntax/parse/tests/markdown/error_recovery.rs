use super::parse_body_with_diagnostics;
use crate::syntax::diagnostic::*;

/* unclosed delimiters as plain text */

// Unclosed [ before newline produces plain text, no diagnostic
#[test]
fn parse_body_should_produce_plain_text_for_unclosed_bracket_before_newline() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[text without closing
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
      (MdText
        "["
        (MdText
          "text"
          " "
          "without"
          " "
          "closing")))
    "\n"))"#
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Unclosed ![ before newline produces plain text, no diagnostic
#[test]
fn parse_body_should_produce_plain_text_for_unclosed_media_bracket_before_newline() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"![alt without closing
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
    (MdText
      "!"
      "["
      (MdText
        "alt"
        " "
        "without"
        " "
        "closing"))
    "\n"))"#
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Square brackets without (url) are plain text with no diagnostics
#[test]
fn parse_body_should_produce_plain_text_for_brackets_without_url() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[Cardelli, 1996] is a reference.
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
    "\n"))"#
  );
  assert!(diagnostics.is_empty());
}

// Tag-style brackets like [Rocq] are plain text
#[test]
fn parse_body_should_produce_plain_text_for_tag_style_brackets() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[Rocq] A command in Rocq.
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
    "\n"))"#
  );
  assert!(diagnostics.is_empty());
}

/* unclosed inline formatting */

// Unclosed bold produces MdBold with newline closer and UnclosedBold diagnostic
#[test]
fn parse_body_should_produce_unclosed_bold_node_and_emit_diagnostic() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"**unclosed bold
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
      (MdBold
        "**"
        (MdText
          "unclosed"
          " "
          "bold")
        "\n"))))"#
  );
  assert_eq!(
    diagnostics,
    vec![TdDiagnosticKind::UnclosedBold {}.into_error(10, 24),]
  );
}

// Mismatched italic and bold markers produce partial tree and multiple diagnostics
#[test]
fn parse_body_should_produce_partial_tree_for_mismatched_inline_formatting() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"*italic **and bold*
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
            "\n"))))))"#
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
