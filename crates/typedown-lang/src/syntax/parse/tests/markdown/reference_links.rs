use super::parse_body_with_diagnostics;

/* reference links */

// Full and collapsed reference links produce MdReferenceLink nodes; definitions produce MdLinkReferenceDefinition
#[test]
fn parse_body_should_produce_reference_link_and_definition_for_bracket_colon_syntax() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"See [full link][ref] and [collapsed][].

[ref]: https://example.com "Example"
[collapsed]: https://example.org
"#,
  );
  assert!(diagnostics.is_empty(), "diagnostics: {:?}", diagnostics);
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
    "\n"))"#
  );
}

// Space between brackets is not treated as reference link syntax
#[test]
fn parse_body_should_produce_plain_text_for_bracket_pair_with_space_between_brackets() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[text] [label]

[label]: https://example.com
"#,
  );
  assert!(diagnostics.is_empty(), "diagnostics: {:?}", diagnostics);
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
    "\n"))"#
  );
}
