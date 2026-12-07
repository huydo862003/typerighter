use super::parse_body;
use expect_test::expect;

#[test]
fn parse_obsidian_callout_note() {
  let tree = parse_body(
    r#"> [!note]
> This is a note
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
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_obsidian_callout_with_title() {
  let tree = parse_body(
    r#"> [!warning] Custom title
> Body content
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
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_obsidian_callout_multiline() {
  let tree = parse_body(
    r#"> [!tip]
> First line
> Second line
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
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_obsidian_callout_empty_body() {
  let tree = parse_body(
    r#"> [!info]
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
          (MdContainerBlock
            ">"
            " "
            "["
            "!"
            "info"
            "]")
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_regular_blockquote_unchanged() {
  let tree = parse_body(
    r#"> Just a regular quote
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
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_obsidian_callout_with_bold_in_body() {
  let tree = parse_body(
    r#"> [!note]
> **Bold** text in body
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
          "\n"))"#]]
  .assert_eq(&tree);
}
