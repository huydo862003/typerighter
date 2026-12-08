use super::super::*;

/* emphasis */

// Bold text produces MdBold node
#[test]
fn parse_body_should_produce_bold_node_for_double_star_text() {
  let tree = parse_body(
    r#"**bold**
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
          "bold")
        "**"))
    "\n"))"#
  );
}

// Italic text produces MdItalic node
#[test]
fn parse_body_should_produce_italic_node_for_single_star_text() {
  let tree = parse_body(
    r#"*italic*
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
          "italic")
        "*"))
    "\n"))"#
  );
}

// Bold italic text produces MdBoldItalic node
#[test]
fn parse_body_should_produce_bold_italic_node_for_triple_star_text() {
  let tree = parse_body(
    r#"***bold italic***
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
      (MdBoldItalic
        "***"
        (MdText
          "bold"
          " "
          "italic")
        "***"))
    "\n"))"#
  );
}

// Strikethrough text produces MdStrikethrough node
#[test]
fn parse_body_should_produce_strikethrough_node_for_double_tilde_text() {
  let tree = parse_body(
    r#"~~struck~~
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
      (MdStrikethrough
        "~~"
        (MdText
          "struck")
        "~~"))
    "\n"))"#
  );
}

// Bold and italic in same paragraph produce separate nodes
#[test]
fn parse_body_should_produce_bold_and_italic_nodes_in_same_paragraph() {
  let tree = parse_body(
    r#"**bold** and *italic* text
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
      (MdText
        " "
        "text"))
    "\n"))"#
  );
}

// Bold followed by strikethrough in same paragraph
#[test]
fn parse_body_should_produce_bold_then_strikethrough_in_paragraph() {
  let tree = parse_body(
    r#"**bold** ~~struck~~ end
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
          "bold")
        "**")
      (MdText
        " ")
      (MdStrikethrough
        "~~"
        (MdText
          "struck")
        "~~")
      (MdText
        " "
        "end"))
    "\n"))"#
  );
}

// Bold in paragraph
#[test]
fn parse_body_should_produce_bold_node_in_paragraph() {
  let tree = parse_body(
    r#"Hello **world**!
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
      (MdBold
        "**"
        (MdText
          "world")
        "**")
      (MdText
        "!"))
    "\n"))"#
  );
}

// Italic inside heading
#[test]
fn parse_body_should_produce_italic_node_inside_heading() {
  let tree = parse_body(
    r#"# *emphasis* title
"#,
  );
  assert_eq!(
    tree,
    r##"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdHeading
      "#"
      " "
      (MdItalic
        "*"
        (MdText
          "emphasis")
        "*")
      (MdText
        " "
        "title"))
    "\n"))"##
  );
}

// Strikethrough inside heading
#[test]
fn parse_body_should_produce_strikethrough_node_inside_heading() {
  let tree = parse_body(
    r#"# ~~old~~ new
"#,
  );
  assert_eq!(
    tree,
    r##"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdHeading
      "#"
      " "
      (MdStrikethrough
        "~~"
        (MdText
          "old")
        "~~")
      (MdText
        " "
        "new"))
    "\n"))"##
  );
}

// Strikethrough inside blockquote
#[test]
fn parse_body_should_produce_strikethrough_node_inside_blockquote() {
  let tree = parse_body(
    r#"> ~~removed~~ text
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
        (MdStrikethrough
          "~~"
          (MdText
            "removed")
          "~~")
        (MdText
          " "
          "text")))
    "\n"))"#
  );
}

// Bold inside list item
#[test]
fn parse_body_should_produce_bold_node_inside_list_item() {
  let tree = parse_body(
    r#"- **bold item**
- normal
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
          (MdBold
            "**"
            (MdText
              "bold"
              " "
              "item")
            "**")))
      "\n"
      (MdBulletListItem
        "-"
        " "
        (MdParagraph
          (MdText
            "normal"))))
    "\n"))"#
  );
}

// Nested bold inside italic (known limitation: produces unclosed italic diagnostic)
#[test]
fn parse_body_should_produce_nested_bold_inside_italic_with_known_limitation() {
  let (tree, _diagnostics) = parse_body_with_diagnostics(
    r#"*hello **world***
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
          "hello"
          " ")
        (MdBold
          "**"
          (MdText
            "world")
          (MdBoldItalic
            "***"
            "\n"))))))"#
  );
}
