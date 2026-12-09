use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;

/* highlight */

// Simple highlight produces MdHighlight node
#[test]
fn parse_body_should_produce_highlight_node_for_double_equals_syntax() {
  let tree = parse_body(
    r#"==highlighted==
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
      (MdHighlight
        "=="
        (MdText
          "highlighted")
        "=="))
    "\n"))"#
  );
}

// Nested bold inside highlight produces MdBold inside MdHighlight
#[test]
fn parse_body_should_produce_bold_node_inside_highlight() {
  let tree = parse_body(
    r#"==**important**==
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
      (MdHighlight
        "=="
        (MdBold
          "**"
          (MdText
            "important")
          "**")
        "=="))
    "\n"))"#
  );
}

// Highlight inside heading produces MdHighlight inside MdHeading
#[test]
fn parse_body_should_produce_highlight_inside_heading() {
  let tree = parse_body(
    r#"## ==important== heading
"#,
  );
  assert_eq!(
    tree,
    r###"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdHeading
      "##"
      " "
      (MdHighlight
        "=="
        (MdText
          "important")
        "==")
      (MdText
        " "
        "heading"))
    "\n"))"###
  );
}

// Mixed bold and plain text inside highlight produces both nodes
#[test]
fn parse_body_should_produce_highlight_with_bold_and_plain_text() {
  let tree = parse_body(
    r#"==**bold** and more==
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
      (MdHighlight
        "=="
        (MdBold
          "**"
          (MdText
            "bold")
          "**")
        (MdText
          " "
          "and"
          " "
          "more")
        "=="))
    "\n"))"#
  );
}

// Space before == prevents it from opening a highlight
#[test]
fn parse_body_should_produce_plain_text_for_double_equals_preceded_by_space() {
  let tree = parse_body(
    r#"a == b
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
        "a"
        " ")
      (MdText
        "==")
      (MdText
        " "
        "b"))
    "\n"))"#
  );
}

// == between inline code spans produces plain text token
#[test]
fn parse_body_should_produce_plain_text_for_double_equals_between_inline_code_spans() {
  let tree = parse_body("`a` == `b`\n");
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
      (InlineCode
        "`a`")
      (MdText
        " ")
      (MdText
        "==")
      (MdText
        " ")
      (InlineCode
        "`b`"))
    "\n"))"#
  );
}

// Unclosed highlight produces MdHighlight with newline closer and UnclosedHighlight diagnostic
#[test]
fn parse_body_should_emit_unclosed_highlight_diagnostic_for_highlight_without_closing_delimiter() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"==unclosed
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
      (MdHighlight
        "=="
        (MdText
          "unclosed")
        "\n"))))"#
  );
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic.kind, TdDiagnosticKind::UnclosedHighlight)),
    "should produce UnclosedHighlight diagnostic, got: {diagnostics:?}"
  );
}
