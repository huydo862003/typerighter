use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;
use expect_test::expect;

#[test]
fn parse_highlight_simple() {
  let tree = parse_body(
    r#"==highlighted==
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
            (MdHighlight
              "=="
              (MdText
                "highlighted")
              "=="))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_highlight_with_nested_bold() {
  let tree = parse_body(
    r#"==**important**==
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
            (MdHighlight
              "=="
              (MdBold
                "**"
                (MdText
                  "important")
                "**")
              "=="))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_highlight_in_heading() {
  let tree = parse_body(
    r#"## ==important== heading
"#,
  );
  expect![[r###"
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
          "\n"))"###]]
  .assert_eq(&tree);
}

#[test]
fn parse_highlight_across_bold() {
  let tree = parse_body(
    r#"==**bold** and more==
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
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_highlight_flanking_space_before_does_not_open() {
  let tree = parse_body(
    r#"a == b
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
              "a"
              " ")
            (MdText
              "==")
            (MdText
              " "
              "b"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_highlight_between_code_spans() {
  let tree = parse_body("`a` == `b`\n");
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
              "`a`")
            (MdText
              " ")
            (MdText
              "==")
            (MdText
              " ")
            (InlineCode
              "`b`"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_highlight_unclosed() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"==unclosed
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
            (MdHighlight
              "=="
              (MdText
                "unclosed")
              "\n"))))"#]]
  .assert_eq(&tree);
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic.kind, TdDiagnosticKind::UnclosedHighlight)),
    "should produce UnclosedHighlight diagnostic, got: {diagnostics:?}"
  );
}
