use expect_test::expect;

use super::parse_body_with_diagnostics;

#[test]
fn parse_reference_link_and_definition() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"See [full link][ref] and [collapsed][].

[ref]: https://example.com "Example"
[collapsed]: https://example.org
"#,
  );
  assert!(diagnostics.is_empty(), "diagnostics: {:?}", diagnostics);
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
              "See"
              " ")
            (MdReferenceLink
              "["
              (MdText
                "full"
                " "
                "link")
              "]"
              "["
              (MdLinkLabel
                "ref")
              "]")
            (MdText
              " "
              "and"
              " ")
            (MdReferenceLink
              "["
              (MdText
                "collapsed")
              "]"
              "["
              (MdLinkLabel)
              "]")
            (MdText
              "."))
          "\n"
          "\n"
          (MdLinkReferenceDefinition
            "["
            (MdLinkLabel
              "ref")
            "]"
            ":"
            " "
            (MdText
              "https"
              ":"
              "//"
              "example"
              "."
              "com")
            " "
            (MdText
              "\""
              "Example"
              "\""))
          "\n"
          (MdLinkReferenceDefinition
            "["
            (MdLinkLabel
              "collapsed")
            "]"
            ":"
            " "
            (MdText
              "https"
              ":"
              "//"
              "example"
              "."
              "org"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_reference_link_with_space_between_brackets_is_plain_text() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[text] [label]

[label]: https://example.com
"#,
  );
  assert!(diagnostics.is_empty(), "diagnostics: {:?}", diagnostics);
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
              "["
              (MdText
                "text")
              "]")
            (MdText
              " ")
            (MdText
              "["
              (MdText
                "label")
              "]"))
          "\n"
          "\n"
          (MdLinkReferenceDefinition
            "["
            (MdLinkLabel
              "label")
            "]"
            ":"
            " "
            (MdText
              "https"
              ":"
              "//"
              "example"
              "."
              "com"))
          "\n"))"#]]
  .assert_eq(&tree);
}
