use expect_test::expect;

use super::super::helpers::*;

// Parses YAML frontmatter with nested mappings and sequences followed by rich markdown body
#[test]
fn parse_typedown_yaml_then_markdown() {
  let input = r#"---
title: test
tags:
  - rust
  - parser
config:
  debug: true
---
# Title

A paragraph with **bold** and *italic*.

- item with [link](url)
- plain item

> A blockquote
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r##"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          (YamlMapping
            ""
            (YamlMappingEntry
              (YamlMappingEntryKey
                "title")
              ":"
              (YamlMappingEntryValue
                (IdentLit
                  " "
                  "test")))
            "\n"
            ""
            (YamlMappingEntry
              (YamlMappingEntryKey
                "tags")
              ":"
              (YamlMappingEntryValue
                (YamlSequence
                  "\n"
                  "  "
                  (YamlSequenceItem
                    "-"
                    (IdentLit
                      " "
                      "rust"))
                  "\n"
                  "  "
                  (YamlSequenceItem
                    "-"
                    (IdentLit
                      " "
                      "parser")))))
            "\n"
            ""
            (YamlMappingEntry
              (YamlMappingEntryKey
                "config")
              ":"
              (YamlMappingEntryValue
                (YamlMapping
                  "\n"
                  "  "
                  (YamlMappingEntry
                    (YamlMappingEntryKey
                      "debug")
                    ":"
                    (YamlMappingEntryValue
                      (IdentLit
                        " "
                        "true"))))))
            "\n"
            "")
          "---"
          "\n")
        (MdBody
          (MdHeading
            "#"
            " "
            (MdText
              "Title"))
          "\n"
          "\n"
          (MdParagraph
            (MdText
              "A"
              " "
              "paragraph"
              " "
              "with"
              " ")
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
              "."))
          "\n"
          "\n"
          (MdBulletList
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "item"
                  " "
                  "with"
                  " ")
                (MdLink
                  "["
                  (MdText
                    "link")
                  "]"
                  "("
                  (MdText
                    "url")
                  ")")))
            "\n"
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "plain"
                  " "
                  "item"))))
          "\n"
          "\n"
          (MdBlockquote
            ">"
            " "
            (MdParagraph
              (MdText
                "A"
                " "
                "blockquote")))
          "\n"))"##]]
  .assert_eq(&tree);
}

// Parses frontmatter with function call (fref) followed by markdown body
#[test]
fn parse_typedown_fref_in_frontmatter_then_markdown() {
  let input = r#"---
_type: Task
title: "Design mockups"
project: fref("/projects/website-redesign.td")
---

Completed **ahead of schedule**.
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  assert!(tree.contains("YamlFrontmatter"), "should have frontmatter");
  assert!(tree.contains("MdBody"), "should have markdown body");
}

// Interpolation with function call in markdown body
#[test]
fn parse_typedown_interpolation_with_fref() {
  let input = r#"---
_type: Person
name: "Alice"
---

Inline formula reference: ${fref("/tasks/implement-auth.td")}
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  assert!(tree.contains("InterpFragment"), "should have interpolation");
  assert!(tree.contains("CallExpr"), "should have function call");
}

// Parses YAML frontmatter with folded block scalar followed by markdown body
#[test]
fn parse_typedown_folded_block_then_markdown() {
  let input = r#"---
desc: >
  folded
  text
title: hi
---
# Hello

world
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r##"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          (YamlMapping
            ""
            (YamlMappingEntry
              (YamlMappingEntryKey
                "desc")
              ":"
              (YamlMappingEntryValue
                (StringLit
                  (YamlFoldedBlockStrLit
                    " "
                    ">"
                    "\n"
                    "  "
                    "folded"
                    "\n"
                    "  "
                    "text"
                    "\n"))))
            ""
            (YamlMappingEntry
              (YamlMappingEntryKey
                "title")
              ":"
              (YamlMappingEntryValue
                (IdentLit
                  " "
                  "hi")))
            "\n"
            "")
          "---"
          "\n")
        (MdBody
          (MdHeading
            "#"
            " "
            (MdText
              "Hello"))
          "\n"
          "\n"
          (MdParagraph
            (MdText
              "world"))
          "\n"))"##]]
  .assert_eq(&tree);
}

// File with no frontmatter parses as empty frontmatter + markdown body
#[test]
fn parse_typedown_no_frontmatter() {
  let input = r#"# Hello

paragraph here
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "should have no diagnostics: {:?}",
    diagnostics
  );
  let tree = render_tree(&ast);
  expect![[r##"
      (SourceFile
        (YamlFrontmatter)
        (MdBody
          (MdHeading
            "#"
            " "
            (MdText
              "Hello"))
          "\n"
          "\n"
          (MdParagraph
            (MdText
              "paragraph"
              " "
              "here"))
          "\n"))"##]]
  .assert_eq(&tree);
}

// Empty file produces empty frontmatter and empty body
#[test]
fn parse_typedown_empty_file() {
  let (ast, diagnostics) = parse("");
  assert!(diagnostics.is_empty());
  let tree = render_tree(&ast);
  expect![[r#"
      (SourceFile
        (YamlFrontmatter)
        (MdBody))"#]]
  .assert_eq(&tree);
}

// Single dash is not a frontmatter opener
#[test]
fn parse_typedown_single_dash_no_frontmatter() {
  let input = "- list item
";
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "should have no diagnostics: {:?}",
    diagnostics
  );
  let tree = render_tree(&ast);
  assert!(
    tree.contains("(YamlFrontmatter)"),
    "should have empty frontmatter"
  );
  assert!(tree.contains("MdBulletList"), "should parse as bullet list");
}

// Double dash is not a frontmatter opener
#[test]
fn parse_typedown_double_dash_no_frontmatter() {
  let input = r"-- not frontmatter
";
  let (ast, diagnostics) = parse(input);
  assert!(diagnostics.is_empty());
  let tree = render_tree(&ast);
  assert!(
    tree.contains("(YamlFrontmatter)"),
    "should have empty frontmatter"
  );
  assert!(tree.contains("MdBody"), "should have markdown body");
}

// Four dashes is not a frontmatter opener
#[test]
fn parse_typedown_four_dashes_no_frontmatter() {
  let input = "---- not frontmatter
";
  let (ast, diagnostics) = parse(input);
  assert!(diagnostics.is_empty());
  let tree = render_tree(&ast);
  assert!(
    tree.contains("(YamlFrontmatter)"),
    "should have empty frontmatter"
  );
  assert!(tree.contains("MdBody"), "should have markdown body");
}

// Parses simple frontmatter and markdown body
#[test]
fn parse_typedown_simple_frontmatter_and_body() {
  let input = r#"---
title: hello
---
# Welcome

paragraph here
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r##"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          (YamlMapping
            ""
            (YamlMappingEntry
              (YamlMappingEntryKey
                "title")
              ":"
              (YamlMappingEntryValue
                (IdentLit
                  " "
                  "hello")))
            "\n"
            "")
          "---"
          "\n")
        (MdBody
          (MdHeading
            "#"
            " "
            (MdText
              "Welcome"))
          "\n"
          "\n"
          (MdParagraph
            (MdText
              "paragraph"
              " "
              "here"))
          "\n"))"##]]
  .assert_eq(&tree);
}

// Parses frontmatter with nested YAML and markdown body
#[test]
fn parse_typedown_complex_frontmatter_and_body() {
  let input = r#"---
title: hello
tags:
  - a
  - b
---
# Heading

- list item
"#;
  let (ast, diagnostics) = parse(input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  let tree = render_tree(&ast);
  expect![[r##"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          (YamlMapping
            ""
            (YamlMappingEntry
              (YamlMappingEntryKey
                "title")
              ":"
              (YamlMappingEntryValue
                (IdentLit
                  " "
                  "hello")))
            "\n"
            ""
            (YamlMappingEntry
              (YamlMappingEntryKey
                "tags")
              ":"
              (YamlMappingEntryValue
                (YamlSequence
                  "\n"
                  "  "
                  (YamlSequenceItem
                    "-"
                    (IdentLit
                      " "
                      "a"))
                  "\n"
                  "  "
                  (YamlSequenceItem
                    "-"
                    (IdentLit
                      " "
                      "b")))))
            "\n"
            "")
          "---"
          "\n")
        (MdBody
          (MdHeading
            "#"
            " "
            (MdText
              "Heading"))
          "\n"
          "\n"
          (MdBulletList
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "list"
                  " "
                  "item"))))
          "\n"))"##]]
  .assert_eq(&tree);
}
