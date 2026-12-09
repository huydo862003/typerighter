use super::parse_body;

/* wiki links */

// Simple wiki link produces MdWikiLink with MdWikiLinkTarget
#[test]
fn parse_body_should_produce_wiki_link_for_double_bracket_syntax() {
  let tree = parse_body("[[Note]]\n");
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
      (MdWikiLink
        "["
        "["
        (MdWikiLinkTarget
          "Note")
        "]"
        "]"))
    "\n"))"#
  );
}

// Wiki link with display text produces MdWikiLink with MdWikiLinkDisplay
#[test]
fn parse_body_should_produce_wiki_link_with_display_text_for_pipe_syntax() {
  let tree = parse_body("[[Note|Display text]]\n");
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
      (MdWikiLink
        "["
        "["
        (MdWikiLinkTarget
          "Note")
        "|"
        (MdWikiLinkDisplay
          "Display"
          " "
          "text")
        "]"
        "]"))
    "\n"))"#
  );
}

// Wiki link with heading fragment produces MdWikiLinkTarget with hash token
#[test]
fn parse_body_should_produce_wiki_link_with_heading_fragment_for_hash_syntax() {
  let tree = parse_body("[[Note#Heading]]\n");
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
    (MdParagraph
      (MdWikiLink
        "["
        "["
        (MdWikiLinkTarget
          "Note"
          "#"
          "Heading")
        "]"
        "]"))
    "\n"))"##
  );
}

// Wiki link with block ID fragment produces MdWikiLinkTarget with caret token
#[test]
fn parse_body_should_produce_wiki_link_with_block_id_fragment_for_caret_syntax() {
  let tree = parse_body("[[Note#^blockid]]\n");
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
    (MdParagraph
      (MdWikiLink
        "["
        "["
        (MdWikiLinkTarget
          "Note"
          "#"
          "^"
          "blockid")
        "]"
        "]"))
    "\n"))"##
  );
}

// Same-file heading wiki link produces MdWikiLinkTarget starting with hash
#[test]
fn parse_body_should_produce_wiki_link_for_same_file_heading_reference() {
  let tree = parse_body("[[#Heading]]\n");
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
    (MdParagraph
      (MdWikiLink
        "["
        "["
        (MdWikiLinkTarget
          "#"
          "Heading")
        "]"
        "]"))
    "\n"))"##
  );
}

// Same-file block ID wiki link produces MdWikiLinkTarget starting with hash and caret
#[test]
fn parse_body_should_produce_wiki_link_for_same_file_block_id_reference() {
  let tree = parse_body("[[#^blockid]]\n");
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
    (MdParagraph
      (MdWikiLink
        "["
        "["
        (MdWikiLinkTarget
          "#"
          "^"
          "blockid")
        "]"
        "]"))
    "\n"))"##
  );
}

// Wiki link inline in paragraph produces surrounding MdText nodes
#[test]
fn parse_body_should_produce_wiki_link_surrounded_by_text_in_paragraph() {
  let tree = parse_body("text [[Note]] more\n");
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
        "text"
        " ")
      (MdWikiLink
        "["
        "["
        (MdWikiLinkTarget
          "Note")
        "]"
        "]")
      (MdText
        " "
        "more"))
    "\n"))"#
  );
}

/* block IDs */

// Block ID definition at end of paragraph produces MdBlockId node
#[test]
fn parse_body_should_produce_block_id_node_for_caret_identifier_at_end_of_paragraph() {
  let tree = parse_body("Some paragraph ^my-block\n");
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
        "Some"
        " "
        "paragraph"
        " ")
      (MdBlockId
        "^"
        "my"
        "-"
        "block"))
    "\n"))"#
  );
}
