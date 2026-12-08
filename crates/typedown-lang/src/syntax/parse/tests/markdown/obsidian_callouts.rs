use super::parse_body;

/* obsidian callouts */

// Callout without title produces MdContainerBlock with [!type] tokens and body slot
#[test]
fn parse_body_should_produce_container_block_for_obsidian_callout_note() {
  let tree = parse_body(
    r#"> [!note]
> This is a note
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
    (MdContainerBlock
      ">"
      " "
      "["
      "!"
      "note"
      "]"
      (MdContainerSlot
        "\n"
        (MdPrefix
          ">"
          " ")
        (MdParagraph
          (MdText
            "This"
            " "
            "is"
            " "
            "a"
            " "
            "note"))))
    "\n"))"#
  );
}

// Callout with custom title produces MdContainerBlock with title tokens after ]
#[test]
fn parse_body_should_produce_container_block_for_obsidian_callout_with_custom_title() {
  let tree = parse_body(
    r#"> [!warning] Custom title
> Body content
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
    (MdContainerBlock
      ">"
      " "
      "["
      "!"
      "warning"
      "]"
      " "
      "Custom"
      " "
      "title"
      (MdContainerSlot
        "\n"
        (MdPrefix
          ">"
          " ")
        (MdParagraph
          (MdText
            "Body"
            " "
            "content"))))
    "\n"))"#
  );
}

// Multiline callout body produces multiple continuation lines in the slot
#[test]
fn parse_body_should_produce_container_block_with_multiline_body_for_obsidian_callout() {
  let tree = parse_body(
    r#"> [!tip]
> First line
> Second line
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
    (MdContainerBlock
      ">"
      " "
      "["
      "!"
      "tip"
      "]"
      (MdContainerSlot
        "\n"
        (MdPrefix
          ">"
          " ")
        (MdParagraph
          (MdText
            "First"
            " "
            "line")
          "\n"
          (MdText
            ">"
            " "
            "Second"
            " "
            "line"))))
    "\n"))"#
  );
}

// Callout with no body lines produces MdContainerBlock without a slot
#[test]
fn parse_body_should_produce_container_block_without_slot_for_empty_obsidian_callout() {
  let tree = parse_body(
    r#"> [!info]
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
    (MdContainerBlock
      ">"
      " "
      "["
      "!"
      "info"
      "]")
    "\n"))"#
  );
}

// Regular blockquote (no [!type]) produces MdBlockquote, not MdContainerBlock
#[test]
fn parse_body_should_produce_blockquote_for_regular_gt_prefix_without_callout_marker() {
  let tree = parse_body(
    r#"> Just a regular quote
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
          "Just"
          " "
          "a"
          " "
          "regular"
          " "
          "quote")))
    "\n"))"#
  );
}

// Callout body with bold inline markup produces MdBold inside the slot paragraph
#[test]
fn parse_body_should_produce_bold_node_inside_obsidian_callout_body() {
  let tree = parse_body(
    r#"> [!note]
> **Bold** text in body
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
    (MdContainerBlock
      ">"
      " "
      "["
      "!"
      "note"
      "]"
      (MdContainerSlot
        "\n"
        (MdPrefix
          ">"
          " ")
        (MdParagraph
          (MdBold
            "**"
            (MdText
              "Bold")
            "**")
          (MdText
            " "
            "text"
            " "
            "in"
            " "
            "body"))))
    "\n"))"#
  );
}
