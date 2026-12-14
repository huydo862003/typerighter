use super::parse_frontmatter;
use crate::tests::utils::parse::*;

/* flow sequences */

// Flow sequence `[1, 2]` produces ListLit node
#[test]
fn parse_frontmatter_should_produce_list_lit_for_flow_sequence() {
  let tree = parse_frontmatter(r#"tags: [1, 2]"#);
  assert_eq!(
    tree,
    r#"(YamlFrontmatter
  ""
  "---"
  "\n"
  (YamlMapping
    ""
    (YamlMappingEntry
      (YamlMappingEntryKey
        "tags")
      ":"
      (YamlMappingEntryValue
        (ListLit
          " "
          "["
          (ListItem
            (NumberLit
              "1"))
          ","
          (ListItem
            (NumberLit
              " "
              "2"))
          "]")))
    "\n"
    "")
  "---"
  "\n")"#
  );
}

/* block sequences */

// Block sequence produces YamlSequence node
#[test]
fn parse_frontmatter_should_produce_yaml_sequence_for_block_sequence() {
  let tree = parse_frontmatter(
    r#"items:
  - 1
  - 2"#,
  );
  assert_eq!(
    tree,
    r#"(YamlFrontmatter
  ""
  "---"
  "\n"
  (YamlMapping
    ""
    (YamlMappingEntry
      (YamlMappingEntryKey
        "items")
      ":"
      (YamlMappingEntryValue
        (YamlSequence
          "\n"
          "  "
          (YamlSequenceItem
            "-"
            (NumberLit
              " "
              "1"))
          "\n"
          "  "
          (YamlSequenceItem
            "-"
            (NumberLit
              " "
              "2")))))
    "\n"
    "")
  "---"
  "\n")"#
  );
}

/* nested mappings */

// Nested mapping value produces nested YamlMapping node
#[test]
fn parse_frontmatter_should_produce_nested_mapping_for_indented_value() {
  let tree = parse_frontmatter(
    r#"outer:
  inner: 1"#,
  );
  assert_eq!(
    tree,
    r#"(YamlFrontmatter
  ""
  "---"
  "\n"
  (YamlMapping
    ""
    (YamlMappingEntry
      (YamlMappingEntryKey
        "outer")
      ":"
      (YamlMappingEntryValue
        (YamlMapping
          "\n"
          "  "
          (YamlMappingEntry
            (YamlMappingEntryKey
              "inner")
            ":"
            (YamlMappingEntryValue
              (NumberLit
                " "
                "1"))))))
    "\n"
    "")
  "---"
  "\n")"#
  );
}

// Sequence value under a mapping key produces YamlSequence
#[test]
fn parse_frontmatter_should_produce_yaml_sequence_as_mapping_value() {
  let tree = parse_frontmatter(
    r#"key:
  - a
  - b"#,
  );
  assert_eq!(
    tree,
    r#"(YamlFrontmatter
  ""
  "---"
  "\n"
  (YamlMapping
    ""
    (YamlMappingEntry
      (YamlMappingEntryKey
        "key")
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
  "\n")"#
  );
}

// Sequence items that are themselves mappings (inline mapping after dash)
#[test]
fn parse_frontmatter_should_produce_mapping_items_in_sequence() {
  let tree = parse_frontmatter(
    r#"items:
  - name: alice
  - name: bob"#,
  );
  assert_eq!(
    tree,
    r#"(YamlFrontmatter
  ""
  "---"
  "\n"
  (YamlMapping
    ""
    (YamlMappingEntry
      (YamlMappingEntryKey
        "items")
      ":"
      (YamlMappingEntryValue
        (YamlSequence
          "\n"
          "  "
          (YamlSequenceItem
            "-"
            (YamlMapping
              " "
              (YamlMappingEntry
                (YamlMappingEntryKey
                  "name")
                ":"
                (YamlMappingEntryValue
                  (IdentLit
                    " "
                    "alice")))
              "\n"
              "  "
              (Error
                "-"
                " ")
              (YamlMappingEntry
                (YamlMappingEntryKey
                  "name")
                ":"
                (YamlMappingEntryValue
                  (IdentLit
                    " "
                    "bob"))))))))
    "\n"
    "")
  "---"
  "\n")"#
  );
}

// Nested sequences (sequence of sequences)
#[test]
fn parse_frontmatter_should_support_nested_sequences() {
  let tree = parse_frontmatter(
    r#"matrix:
  -
    - 1
    - 2
  -
    - 3
    - 4"#,
  );
  assert_eq!(
    tree,
    r#"(YamlFrontmatter
  ""
  "---"
  "\n"
  (YamlMapping
    ""
    (YamlMappingEntry
      (YamlMappingEntryKey
        "matrix")
      ":"
      (YamlMappingEntryValue
        (YamlSequence
          "\n"
          "  "
          (YamlSequenceItem
            "-"
            (YamlSequence
              "\n"
              "    "
              (YamlSequenceItem
                "-"
                (NumberLit
                  " "
                  "1"))
              "\n"
              "    "
              (YamlSequenceItem
                "-"
                (NumberLit
                  " "
                  "2"))))
          "\n"
          "  "
          (YamlSequenceItem
            "-"
            (YamlSequence
              "\n"
              "    "
              (YamlSequenceItem
                "-"
                (NumberLit
                  " "
                  "3"))
              "\n"
              "    "
              (YamlSequenceItem
                "-"
                (NumberLit
                  " "
                  "4")))))))
    "\n"
    "")
  "---"
  "\n")"#
  );
}

// Inline nested sequence `- - 1` produces nested YamlSequence nodes
#[test]
fn parse_frontmatter_should_support_inline_nested_sequence() {
  let tree = parse_frontmatter(
    r#"items:
  - - 1
  - - 2"#,
  );
  assert!(tree.contains("YamlSequence"));
}

// Multiple entries per inline mapping in sequence (name + age)
#[test]
fn parse_frontmatter_should_support_multi_entry_inline_mapping_in_sequence() {
  let tree = parse_frontmatter(
    r#"items:
  - name: alice
    age: 30
  - name: bob
    age: 25"#,
  );
  assert_eq!(
    tree,
    r#"(YamlFrontmatter
  ""
  "---"
  "\n"
  (YamlMapping
    ""
    (YamlMappingEntry
      (YamlMappingEntryKey
        "items")
      ":"
      (YamlMappingEntryValue
        (YamlSequence
          "\n"
          "  "
          (YamlSequenceItem
            "-"
            (YamlMapping
              " "
              (YamlMappingEntry
                (YamlMappingEntryKey
                  "name")
                ":"
                (YamlMappingEntryValue
                  (IdentLit
                    " "
                    "alice")))
              "\n"
              "    "
              (YamlMappingEntry
                (YamlMappingEntryKey
                  "age")
                ":"
                (YamlMappingEntryValue
                  (NumberLit
                    " "
                    "30")))))
          "\n"
          "  "
          (YamlSequenceItem
            "-"
            (YamlMapping
              " "
              (YamlMappingEntry
                (YamlMappingEntryKey
                  "name")
                ":"
                (YamlMappingEntryValue
                  (IdentLit
                    " "
                    "bob")))
              "\n"
              "    "
              (YamlMappingEntry
                (YamlMappingEntryKey
                  "age")
                ":"
                (YamlMappingEntryValue
                  (NumberLit
                    " "
                    "25"))))))))
    "\n"
    "")
  "---"
  "\n")"#
  );
}

// Inline nested sequence with continuation items (- - 1 / - 2)
#[test]
fn parse_frontmatter_should_support_inline_nested_sequence_with_multi_items() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"items:
  - - 1
    - 2
  - - 3
    - 4"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(!tree.contains("Error"));
}

// Multiple top-level keys mixing sequences and mappings
#[test]
fn parse_frontmatter_should_support_multi_key_mixed_sequences_and_mappings() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"users:
  - name: alice
    tags:
      - admin
      - editor
  - name: bob
    tags:
      - viewer
config:
  - ports:
      - 8080
      - 443
    host: localhost
  - ports:
      - 3000
    host: staging
extra:
  enabled: true"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(!tree.contains("Error"));
}

// Sequence where items alternate between list and map types
#[test]
fn parse_frontmatter_should_support_sequence_alternating_list_and_map_items() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"data:
  - - 10
    - 20
    - 30
  - key: value
    other: stuff
  - - 40
    - 50"#
  );
  let (ast, diagnostics) = parse(&full);
  assert_eq!(diagnostics, vec![]);
  let tree = render_tree(&ast);
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    (YamlMapping
      ""
      (YamlMappingEntry
        (YamlMappingEntryKey
          "data")
        ":"
        (YamlMappingEntryValue
          (YamlSequence
            "\n"
            "  "
            (YamlSequenceItem
              "-"
              (YamlSequence
                " "
                (YamlSequenceItem
                  "-"
                  (NumberLit
                    " "
                    "10"))
                "\n"
                "    "
                (YamlSequenceItem
                  "-"
                  (NumberLit
                    " "
                    "20"))
                "\n"
                "    "
                (YamlSequenceItem
                  "-"
                  (NumberLit
                    " "
                    "30"))))
            "\n"
            "  "
            (YamlSequenceItem
              "-"
              (YamlMapping
                " "
                (YamlMappingEntry
                  (YamlMappingEntryKey
                    "key")
                  ":"
                  (YamlMappingEntryValue
                    (IdentLit
                      " "
                      "value")))
                "\n"
                "    "
                (YamlMappingEntry
                  (YamlMappingEntryKey
                    "other")
                  ":"
                  (YamlMappingEntryValue
                    (IdentLit
                      " "
                      "stuff")))))
            "\n"
            "  "
            (YamlSequenceItem
              "-"
              (YamlSequence
                " "
                (YamlSequenceItem
                  "-"
                  (NumberLit
                    " "
                    "40"))
                "\n"
                "    "
                (YamlSequenceItem
                  "-"
                  (NumberLit
                    " "
                    "50")))))))
      "\n"
      "")
    "---"
    "\n")
  (MdBody))"#
  );
}

// Deeply nested sequence of sequences of sequences
#[test]
fn parse_frontmatter_should_support_triple_nested_sequences() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"matrix:
  - - - 1
      - 2
    - - 3
      - 4
  - - - 5
      - 6"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(!tree.contains("Error"));
}

// Map value is a sequence whose items are maps containing sequences
#[test]
fn parse_frontmatter_should_support_map_of_seq_of_map_of_seq() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"teams:
  - members:
      - alice
      - bob
    projects:
      - alpha
      - beta
  - members:
      - charlie
    projects:
      - gamma
settings:
  debug: true"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    (YamlMapping
      ""
      (YamlMappingEntry
        (YamlMappingEntryKey
          "teams")
        ":"
        (YamlMappingEntryValue
          (YamlSequence
            "\n"
            "  "
            (YamlSequenceItem
              "-"
              (YamlMapping
                " "
                (YamlMappingEntry
                  (YamlMappingEntryKey
                    "members")
                  ":"
                  (YamlMappingEntryValue
                    (YamlSequence
                      "\n"
                      "      "
                      (YamlSequenceItem
                        "-"
                        (IdentLit
                          " "
                          "alice"))
                      "\n"
                      "      "
                      (YamlSequenceItem
                        "-"
                        (IdentLit
                          " "
                          "bob")))))
                "\n"
                "    "
                (YamlMappingEntry
                  (YamlMappingEntryKey
                    "projects")
                  ":"
                  (YamlMappingEntryValue
                    (YamlSequence
                      "\n"
                      "      "
                      (YamlSequenceItem
                        "-"
                        (IdentLit
                          " "
                          "alpha"))
                      "\n"
                      "      "
                      (YamlSequenceItem
                        "-"
                        (IdentLit
                          " "
                          "beta")))))))
            "\n"
            "  "
            (YamlSequenceItem
              "-"
              (YamlMapping
                " "
                (YamlMappingEntry
                  (YamlMappingEntryKey
                    "members")
                  ":"
                  (YamlMappingEntryValue
                    (YamlSequence
                      "\n"
                      "      "
                      (YamlSequenceItem
                        "-"
                        (IdentLit
                          " "
                          "charlie")))))
                "\n"
                "    "
                (YamlMappingEntry
                  (YamlMappingEntryKey
                    "projects")
                  ":"
                  (YamlMappingEntryValue
                    (YamlSequence
                      "\n"
                      "      "
                      (YamlSequenceItem
                        "-"
                        (IdentLit
                          " "
                          "gamma"))))))))))
      "\n"
      ""
      (YamlMappingEntry
        (YamlMappingEntryKey
          "settings")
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
  (MdBody))"#
  );
}

// Inline sequence items where first is a map, next is a list, third is a map
#[test]
fn parse_frontmatter_should_support_inline_seq_alternating_map_and_list() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"mixed:
  - a: 1
    b: 2
  - - x
    - y
  - c: 3"#
  );
  let (ast, diagnostics) = parse(&full);
  assert_eq!(diagnostics, vec![]);
  let tree = render_tree(&ast);
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    (YamlMapping
      ""
      (YamlMappingEntry
        (YamlMappingEntryKey
          "mixed")
        ":"
        (YamlMappingEntryValue
          (YamlSequence
            "\n"
            "  "
            (YamlSequenceItem
              "-"
              (YamlMapping
                " "
                (YamlMappingEntry
                  (YamlMappingEntryKey
                    "a")
                  ":"
                  (YamlMappingEntryValue
                    (NumberLit
                      " "
                      "1")))
                "\n"
                "    "
                (YamlMappingEntry
                  (YamlMappingEntryKey
                    "b")
                  ":"
                  (YamlMappingEntryValue
                    (NumberLit
                      " "
                      "2")))))
            "\n"
            "  "
            (YamlSequenceItem
              "-"
              (YamlSequence
                " "
                (YamlSequenceItem
                  "-"
                  (IdentLit
                    " "
                    "x"))
                "\n"
                "    "
                (YamlSequenceItem
                  "-"
                  (IdentLit
                    " "
                    "y"))))
            "\n"
            "  "
            (YamlSequenceItem
              "-"
              (YamlMapping
                " "
                (YamlMappingEntry
                  (YamlMappingEntryKey
                    "c")
                  ":"
                  (YamlMappingEntryValue
                    (NumberLit
                      " "
                      "3")))
                "\n"
                ""))))))
    "---"
    "\n")
  (MdBody))"#
  );
}

// Sequence mixing single and multi-item inner sequences
#[test]
fn parse_frontmatter_should_support_sequence_with_mixed_single_and_multi_inner_items() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"values:
  - - 1
  - - 2
    - 3
  - - 4"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(!tree.contains("Error"));
}

// Mapping values that are sequences with block strings and nested mappings
#[test]
fn parse_frontmatter_should_support_complex_mixed_block_strings_and_nesting() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"items:
  - name: alice
    bio: >
      alice is
      great
  - name: bob
    bio: |
      bob is
      cool
settings:
  debug: true"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(tree.contains("YamlFoldedBlockStrLit"));
  assert!(tree.contains("YamlLiteralBlockStrLit"));
  assert!(!tree.contains("Error"));
}

// Deeply nested: map -> seq -> map -> folded block string
#[test]
fn parse_frontmatter_should_support_deep_nesting_with_block_string() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"outer:
  - inner:
      desc: >
        nested
        folded"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(tree.contains("YamlFoldedBlockStrLit"));
  assert!(!tree.contains("Error"));
}

// Sequence with empty dash items followed by nested content
#[test]
fn parse_frontmatter_should_support_sequence_with_empty_dash_then_nested() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"matrix:
  -
    - 1
    - 2
  - 3"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(!tree.contains("Error"));
}
