use super::super::*;

/* mixed inline elements */

// Paragraph with italic and link produces both nodes
#[test]
fn parse_body_should_produce_italic_and_link_in_paragraph() {
  let tree = parse_body(
    r#"Hello *world* and [link](url)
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
        "Hello"
        " ")
      (MdItalic
        "*"
        (MdText
          "world")
        "*")
      (MdText
        " "
        "and"
        " ")
      (MdLink
        "["
        (MdText
          "link")
        "]"
        "("
        (MdText
          "url")
        ")"))
    "\n"))"#
  );
}

// Link inside blockquote produces MdLink inside MdBlockquote
#[test]
fn parse_body_should_produce_link_node_inside_blockquote() {
  let tree = parse_body(
    r#"> see [here](url)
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
    (MdBlockquote
      ">"
      " "
      (MdParagraph
        (MdText
          "see"
          " ")
        (MdLink
          "["
          (MdText
            "here")
          "]"
          "("
          (MdText
            "url")
          ")")))
    "\n"))"#
  );
}

// Link inside list item produces MdLink inside MdBulletListItem
#[test]
fn parse_body_should_produce_link_node_inside_list_item() {
  let tree = parse_body(
    r#"- see [here](url) for info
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
    (MdBulletList
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "see"
            " ")
          (MdLink
            "["
            (MdText
              "here")
            "]"
            "("
            (MdText
              "url")
            ")")
          (MdText
            " "
            "for"
            " "
            "info"))))
    "\n"))"#
  );
}

// Media in paragraph produces MdMedia node
#[test]
fn parse_body_should_produce_media_node_in_paragraph() {
  let tree = parse_body(
    r#"See ![photo](img.png) here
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
        "See"
        " ")
      (MdMedia
        "!"
        "["
        (MdText
          "photo")
        "]"
        "("
        (MdText
          "img"
          "."
          "png")
        ")")
      (MdText
        " "
        "here"))
    "\n"))"#
  );
}

// Ordered list with links produces MdOrderedList with MdLink items
#[test]
fn parse_body_should_produce_ordered_list_with_link_items() {
  let tree = parse_body(
    r#"1. [first](a)
2. [second](b)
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
    (MdOrderedList
      (MdOrderedListItem
        "1"
        "."
        " "
        (MdParagraph
          (MdLink
            "["
            (MdText
              "first")
            "]"
            "("
            (MdText
              "a")
            ")")))
      "\n"
      (MdOrderedListItem
        "2"
        "."
        " "
        (MdParagraph
          (MdLink
            "["
            (MdText
              "second")
            "]"
            "("
            (MdText
              "b")
            ")"))))
    "\n"))"#
  );
}

// Multiple links in one paragraph produce multiple MdLink nodes
#[test]
fn parse_body_should_produce_multiple_link_nodes_in_paragraph() {
  let tree = parse_body(
    r#"[a](x) and [b](y) and [c](z)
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
          "a")
        "]"
        "("
        (MdText
          "x")
        ")")
      (MdText
        " "
        "and"
        " ")
      (MdLink
        "["
        (MdText
          "b")
        "]"
        "("
        (MdText
          "y")
        ")")
      (MdText
        " "
        "and"
        " ")
      (MdLink
        "["
        (MdText
          "c")
        "]"
        "("
        (MdText
          "z")
        ")"))
    "\n"))"#
  );
}

/* backslash escapes */

// Backslash escape prevents italic interpretation
#[test]
fn parse_body_should_not_produce_italic_for_backslash_escaped_star() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"\*not italic\*
"#,
  );
  assert!(
    !tree.contains("MdItalic"),
    r"escaped * should not create italic:
{tree}"
  );
  assert!(
    tree.contains("*"),
    r"escaped * should appear as literal:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Backslash escape prevents link interpretation
#[test]
fn parse_body_should_not_produce_link_for_backslash_escaped_bracket() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"\[not a link\]
"#,
  );
  assert!(
    !tree.contains("MdLink"),
    r"escaped [ should not create link:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Backslash escape prevents heading interpretation
#[test]
fn parse_body_should_not_produce_heading_for_backslash_escaped_hash() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"\# not a heading
"#,
  );
  assert!(
    !tree.contains("MdHeading"),
    r"escaped # should not create heading:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}

// Backslash before non-escapable char is kept as literal
#[test]
fn parse_body_should_keep_backslash_as_literal_for_non_escapable_char() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"\a plain text
"#,
  );
  assert!(
    tree.contains(r"\"),
    r"backslash should be literal:
{tree}"
  );
  assert!(diagnostics.is_empty(), "got: {diagnostics:?}");
}
