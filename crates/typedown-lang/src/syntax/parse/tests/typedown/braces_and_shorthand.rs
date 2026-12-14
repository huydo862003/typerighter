use crate::tests::utils::parse::*;

/* container shorthand syntax */

// [[[name]]] triple brackets parse as container shorthand without frontmatter
#[test]
fn parse_container_shorthand_should_produce_correct_tree_without_frontmatter() {
  let input = r"[[[toc]]]
";
  let (ast, diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// [[name]] is now always a wiki link
#[test]
fn parse_double_bracket_should_produce_wiki_link_not_shorthand() {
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

// [[[{}]]] with empty brace body is still a container shorthand
#[test]
fn parse_empty_shorthand_body_should_still_produce_container_shorthand() {
  let input = "[[[{}]]]\n";
  let (ast, _diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert!(
    tree.contains("MdContainerShorthand"),
    "[[[{{}}]]] should still parse as MdContainerShorthand: {tree}"
  );
}

// [[[vid]]] parses as container shorthand with no diagnostics
#[test]
fn parse_partial_shorthand_should_produce_container_shorthand() {
  let input = "[[[vid]]]\n";
  let (ast, diagnostics) = parse(input);
  let tree = render_tree(&ast);
  assert!(tree.contains("MdContainerShorthand"), "{tree}");
  assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

/* brace handling in prose */

// Braces in prose are parsed as text tokens
#[test]
fn parse_braces_in_prose_should_produce_text_tokens() {
  let input = r"hello {world}
";
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter)
  (MdBody
    (MdParagraph
      (MdText
        "hello"
        " "
        "{"
        "world"
        "}"))
    "\n"))"#
  );
}

// Braces inside a container block are parsed as text
#[test]
fn parse_braces_in_container_should_produce_text_tokens() {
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
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

// Braces inside inline code are part of the code token
#[test]
fn parse_inline_code_with_braces_should_be_single_code_token() {
  let input = r#"text `{}` more
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

// Backslash-escaped braces are parsed as text
#[test]
fn parse_backslash_escaped_braces_should_produce_text_tokens() {
  let input = r#"hello \{world\}
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter)
  (MdBody
    (MdParagraph
      (MdText
        "hello"
        " "
        "\\{"
        "world"
        "\\}"))
    "\n"))"#
  );
}
