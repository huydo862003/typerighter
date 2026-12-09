use super::parse_body;

/* heading levels */

// Level-1 heading produces MdHeading node
#[test]
fn parse_body_should_produce_heading_for_h1() {
  let tree = parse_body(
    r#"# Hello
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
      (MdText
        "Hello"))
    "\n"))"##
  );
}

// Headings of levels 1, 2, and 3 produce MdHeading nodes with the right markers
#[test]
fn parse_body_should_produce_headings_for_levels_one_two_three() {
  let tree = parse_body(
    r#"# H1
## H2
### H3
"#,
  );
  assert_eq!(
    tree,
    r####"(SourceFile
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
    "\n"))"####
  );
}
