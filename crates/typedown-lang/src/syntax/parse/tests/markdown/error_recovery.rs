use super::parse_body_with_diagnostics;
use crate::syntax::diagnostic::*;
use expect_test::expect;

// Recovers from unclosed link, emits UnclosedLink diagnostic
// Unclosed [ before newline is treated as plain text, no diagnostic
#[test]
fn parse_unclosed_bracket_as_text() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[text without closing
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
              "["
              (MdText
                "text"
                " "
                "without"
                " "
                "closing")))
          "\n"))"#]]
  .assert_eq(&tree);
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Unclosed ![ before newline is treated as plain text, no diagnostic
#[test]
fn parse_unclosed_media_bracket_as_text() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"![alt without closing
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
          (MdText
            "!"
            "["
            (MdText
              "alt"
              " "
              "without"
              " "
              "closing"))
          "\n"))"#]]
  .assert_eq(&tree);
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Recovers from unclosed bold, emits UnclosedBold diagnostic
#[test]
fn recover_unclosed_bold() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"**unclosed bold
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
                "unclosed"
                " "
                "bold")
              "\n"))))"#]]
  .assert_eq(&tree);
  assert_eq!(
    diagnostics,
    vec![TdDiagnosticKind::UnclosedBold {}.into_error(10, 24),]
  );
}

// Recovers from mismatched italic and bold markers
#[test]
fn recover_mismatched_inline_formatting() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"*italic **and bold*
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
                  "\n"))))))"#]]
  .assert_eq(&tree);

  assert_eq!(
    diagnostics,
    vec![
      TdDiagnosticKind::UnclosedItalic {}.into_error(27, 28),
      TdDiagnosticKind::UnclosedBold {}.into_error(18, 28),
      TdDiagnosticKind::UnclosedItalic {}.into_error(15, 28),
    ]
  );
}

// Square brackets without `(url)` are plain text, not links
#[test]
fn parse_brackets_without_url_are_plain_text() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[Cardelli, 1996] is a reference.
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
          "\n"))"#]]
  .assert_eq(&tree);
  assert!(diagnostics.is_empty());
}

// Tag-style brackets like [Rocq] are plain text
#[test]
fn parse_tag_brackets_are_plain_text() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[Rocq] A command in Rocq.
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
          "\n"))"#]]
  .assert_eq(&tree);
  assert!(diagnostics.is_empty());
}
