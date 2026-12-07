use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;
use expect_test::expect;

#[test]
fn parse_comment_simple() {
  let tree = parse_body(
    r#"%%hidden%%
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
            (MdComment
              "%%"
              "hidden"
              "%%"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_comment_in_paragraph() {
  let tree = parse_body(
    r#"before %%hidden%% after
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
              "before"
              " ")
            (MdComment
              "%%"
              "hidden"
              "%%")
            (MdText
              " "
              "after"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_comment_multiword() {
  let tree = parse_body(
    r#"%%this is a longer hidden comment%%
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
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_comment_in_heading() {
  let tree = parse_body(
    r#"## Visible %%hidden%% heading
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
          "\n"))"###]]
  .assert_eq(&tree);
}

#[test]
fn parse_comment_unclosed() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"%%unclosed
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
            (MdComment
              "%%"
              "unclosed"
              "\n"))))"#]]
  .assert_eq(&tree);
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic.kind, TdDiagnosticKind::UnclosedComment)),
    "should produce UnclosedComment diagnostic, got: {diagnostics:?}"
  );
}
