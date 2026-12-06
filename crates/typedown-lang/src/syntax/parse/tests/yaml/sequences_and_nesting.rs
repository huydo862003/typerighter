use super::super::helpers::*;
use super::parse_frontmatter;
use expect_test::expect;

// Flow sequences
#[test]
fn flow_list_value() {
  let tree = parse_frontmatter(r#"tags: [1, 2]"#);
  expect![[r#"
      (YamlFrontmatter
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
        "\n")"#]]
  .assert_eq(&tree);
}

// Block sequences
#[test]
fn block_sequence() {
  let tree = parse_frontmatter(
    r#"items:
  - 1
  - 2"#,
  );
  expect![[r#"
      (YamlFrontmatter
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
        "\n")"#]]
  .assert_eq(&tree);
}

// Nested mappings
#[test]
fn nested_mapping() {
  let tree = parse_frontmatter(
    r#"outer:
  inner: 1"#,
  );
  expect![[r#"
      (YamlFrontmatter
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
        "\n")"#]]
  .assert_eq(&tree);
}

// Sequence in mapping
#[test]
fn sequence_in_mapping() {
  let tree = parse_frontmatter(
    r#"key:
  - a
  - b"#,
  );
  expect![[r#"
      (YamlFrontmatter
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
        "\n")"#]]
  .assert_eq(&tree);
}

// Mapping in sequence
#[test]
fn mapping_in_sequence() {
  let tree = parse_frontmatter(
    r#"items:
  - name: alice
  - name: bob"#,
  );
  expect![[r#"
      (YamlFrontmatter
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
        "\n")"#]]
  .assert_eq(&tree);
}

// Nested sequences
#[test]
fn nested_sequence() {
  let tree = parse_frontmatter(
    r#"matrix:
  -
    - 1
    - 2
  -
    - 3
    - 4"#,
  );
  expect![[r#"
      (YamlFrontmatter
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
        "\n")"#]]
  .assert_eq(&tree);
}

#[test]
fn inline_nested_sequence() {
  let tree = parse_frontmatter(
    r#"items:
  - - 1
  - - 2"#,
  );
  assert!(tree.contains("YamlSequence"));
}

#[test]
fn multi_entry_inline_mapping() {
  let tree = parse_frontmatter(
    r#"items:
  - name: alice
    age: 30
  - name: bob
    age: 25"#,
  );
  expect![[r#"
      (YamlFrontmatter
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
        "\n")"#]]
  .assert_eq(&tree);
}

// Inline nested sequence with continuation items
#[test]
fn inline_nested_sequence_multi_items() {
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

// Multiple top-level keys, values mixing sequences and mappings
#[test]
fn multi_key_mixed_seq_and_map() {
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

// Sequence where first item is a list, second is a map, third is a list again
#[test]
fn seq_alternating_list_and_map() {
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
  expect![[r#"
      (SourceFile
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
        (MdBody))"#]]
  .assert_eq(&tree);
}

// Deeply nested sequence of sequences of sequences
#[test]
fn triple_nested_sequence() {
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
fn map_of_seq_of_map_of_seq() {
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
  expect![[r#"
      (SourceFile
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
        (MdBody))"#]]
  .assert_eq(&tree);
}

// Inline sequence items where one is a map and next is a sequence
#[test]
fn inline_seq_first_map_then_list() {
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
  expect![[r#"
      (SourceFile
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
        (MdBody))"#]]
  .assert_eq(&tree);
}

#[test]
fn seq_mixed_single_and_multi_inner() {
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

// Mixed: mapping values are sequences with block strings and nested mappings
#[test]
fn complex_mixed_block_strings_and_nesting() {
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
fn deep_nested_with_block_string() {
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

// Sequence with empty items followed by nested content
#[test]
fn seq_empty_dash_then_nested() {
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
