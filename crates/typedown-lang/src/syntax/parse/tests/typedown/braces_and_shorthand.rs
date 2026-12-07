use expect_test::expect;

use super::super::helpers::*;

#[test]
fn parse_typedown_container_shorthand_no_frontmatter() {
  let input = r"[[[toc]]]
";
  let (ast, diagnostics) = parse(input);
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdContainerShorthand
            "["
            "["
            "["
            "toc"
            "]"
            "]"
            "]")
          "\n"))"#]]
  .assert_eq(&tree);
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// [[name]] is now always a wiki link
#[test]
fn parse_wiki_link_double_bracket_is_not_shorthand() {
  let input = "[[toc]]\n";
  let (ast, _diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert!(
    tree.contains("MdWikiLink"),
    "[[toc]] double brackets should parse as MdWikiLink: {tree}"
  );
  assert!(
    !tree.contains("MdContainerShorthand"),
    "[[toc]] double brackets should not be MdContainerShorthand: {tree}"
  );
}

#[test]
fn parse_empty_shorthand() {
  let input = "[[[{}]]]\n";
  let (ast, _diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert!(
    tree.contains("MdContainerShorthand"),
    "[[[{{}}]]] should still parse as MdContainerShorthand: {tree}"
  );
}

#[test]
fn parse_partial_shorthand() {
  let input = "[[[vid]]]\n";
  let (ast, diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert!(tree.contains("MdContainerShorthand"), "{tree}");
  assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

// Braces in prose are parsed as text tokens
#[test]
fn parse_braces_in_prose() {
  let input = r"hello {world}
";
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdParagraph
            (MdText
              "hello"
              " "
              "{"
              "world"
              "}"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Braces inside a container block are parsed as text
#[test]
fn parse_braces_in_container() {
  let input = r#"::: tip
braces {} here
:::
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdContainerBlock
            ":::"
            " "
            "tip"
            "\n"
            (MdContainerSlot
              (MdParagraph
                (MdText
                  "braces"
                  " "
                  "{"
                  "}"
                  " "
                  "here")))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

// Braces inside inline code are part of the code token
#[test]
fn parse_inline_code_with_braces() {
  let input = r#"text `{}` more
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdParagraph
            (MdText
              "text"
              " ")
            (InlineCode
              "`{}`")
            (MdText
              " "
              "more"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Backslash-escaped braces are parsed as text
#[test]
fn parse_backslash_brace() {
  let input = r#"hello \{world\}
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdParagraph
            (MdText
              "hello"
              " "
              "\\{"
              "world"
              "\\}"))
          "\n"))"#]]
  .assert_eq(&tree);
}
