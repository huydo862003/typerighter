use super::parse_body;
use expect_test::expect;

#[test]
fn parse_wiki_link_simple() {
  let tree = parse_body("[[Note]]\n");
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
            (MdWikiLink
              "["
              "["
              (MdWikiLinkTarget
                "Note")
              "]"
              "]"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_wiki_link_with_display_text() {
  let tree = parse_body("[[Note|Display text]]\n");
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
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_wiki_link_with_heading_fragment() {
  let tree = parse_body("[[Note#Heading]]\n");
  expect![[r##"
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
            (MdWikiLink
              "["
              "["
              (MdWikiLinkTarget
                "Note"
                "#"
                "Heading")
              "]"
              "]"))
          "\n"))"##]]
  .assert_eq(&tree);
}

#[test]
fn parse_wiki_link_with_block_id_fragment() {
  let tree = parse_body("[[Note#^blockid]]\n");
  expect![[r##"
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
          "\n"))"##]]
  .assert_eq(&tree);
}

#[test]
fn parse_wiki_link_same_file_heading() {
  let tree = parse_body("[[#Heading]]\n");
  expect![[r##"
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
            (MdWikiLink
              "["
              "["
              (MdWikiLinkTarget
                "#"
                "Heading")
              "]"
              "]"))
          "\n"))"##]]
  .assert_eq(&tree);
}

#[test]
fn parse_wiki_link_same_file_block_id() {
  let tree = parse_body("[[#^blockid]]\n");
  expect![[r##"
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
            (MdWikiLink
              "["
              "["
              (MdWikiLinkTarget
                "#"
                "^"
                "blockid")
              "]"
              "]"))
          "\n"))"##]]
  .assert_eq(&tree);
}

#[test]
fn parse_wiki_link_inline_in_paragraph() {
  let tree = parse_body("text [[Note]] more\n");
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
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_block_id_definition() {
  let tree = parse_body("Some paragraph ^my-block\n");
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
              "Some"
              " "
              "paragraph"
              " ")
            (MdBlockId
              "^"
              "my"
              "-"
              "block"))
          "\n"))"#]]
  .assert_eq(&tree);
}
