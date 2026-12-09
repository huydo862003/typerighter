use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;

/* comments */

// Simple comment produces MdComment node inside paragraph
#[test]
fn parse_body_should_produce_comment_node_for_double_percent_syntax() {
  let tree = parse_body(
    r#"%%hidden%%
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
      (MdComment
        "%%"
        "hidden"
        "%%"))
    "\n"))"#
  );
}

// Comment inline in paragraph produces MdComment between MdText nodes
#[test]
fn parse_body_should_produce_comment_node_surrounded_by_text_in_paragraph() {
  let tree = parse_body(
    r#"before %%hidden%% after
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
        "before"
        " ")
      (MdComment
        "%%"
        "hidden"
        "%%")
      (MdText
        " "
        "after"))
    "\n"))"#
  );
}

// Multi-word comment produces MdComment with multiple text tokens
#[test]
fn parse_body_should_produce_comment_node_with_multiple_tokens_for_multiword_content() {
  let tree = parse_body(
    r#"%%this is a longer hidden comment%%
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
      (MdComment
        "%%"
        "this"
        " "
        "is"
        " "
        "a"
        " "
        "longer"
        " "
        "hidden"
        " "
        "comment"
        "%%"))
    "\n"))"#
  );
}

// Comment inside heading produces MdComment inside MdHeading
#[test]
fn parse_body_should_produce_comment_node_inside_heading() {
  let tree = parse_body(
    r#"## Visible %%hidden%% heading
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
      (MdText
        "Visible"
        " ")
      (MdComment
        "%%"
        "hidden"
        "%%")
      (MdText
        " "
        "heading"))
    "\n"))"###
  );
}

// Unclosed comment produces MdComment with newline closer and UnclosedComment diagnostic
#[test]
fn parse_body_should_emit_unclosed_comment_diagnostic_for_comment_without_closing_delimiter() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"%%unclosed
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
      (MdComment
        "%%"
        "unclosed"
        "\n"))))"#
  );
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic.kind, TdDiagnosticKind::UnclosedComment)),
    "should produce UnclosedComment diagnostic, got: {diagnostics:?}"
  );
}
