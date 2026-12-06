use expect_test::expect;

use super::parse_body;

// Parses a level-1 heading
#[test]
fn parse_heading_simple() {
  let tree = parse_body(
    r#"# Hello
"#,
  );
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
          (MdHeading
            "#"
            " "
            (MdText
              "Hello"))
          "\n"))"##]]
  .assert_eq(&tree);
}

// Parses headings of levels 1, 2, and 3
#[test]
fn parse_heading_levels() {
  let tree = parse_body(
    r#"# H1
## H2
### H3
"#,
  );
  expect![[r####"
      (SourceFile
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
            (MdText
              "H"
              "1"))
          "\n"
          (MdHeading
            "##"
            " "
            (MdText
              "H"
              "2"))
          "\n"
          (MdHeading
            "###"
            " "
            (MdText
              "H"
              "3"))
          "\n"))"####]]
  .assert_eq(&tree);
}
