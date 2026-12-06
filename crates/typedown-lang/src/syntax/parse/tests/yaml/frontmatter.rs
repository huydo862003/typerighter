use super::super::helpers::*;
use super::parse_frontmatter;
use crate::syntax::diagnostic::*;
use expect_test::expect;

// Yaml frontmatter
#[test]
fn empty_frontmatter() {
  let tree = parse_frontmatter(r#""#);
  expect![[r#"
      (YamlFrontmatter
        ""
        "---"
        "\n"
        "\n"
        ""
        "---"
        "\n")"#]]
  .assert_eq(&tree);
}

#[test]
fn recover_yaml_missing_closing_marker() {
  let full = r#"---
key: 1
"#;
  let (ast, diagnostics) = parse(full);
  let root = ast.as_node().unwrap();
  let frontmatter = &root.children()[0];
  let tree = render_tree(frontmatter);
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
              (NumberLit
                " "
                "1"))))
        "\n"
        (Error
          ""))"#]]
  .assert_eq(&tree);
  assert_eq!(
    diagnostics,
    vec![TdDiagnosticKind::MissingFrontmatterMarker {}.into_error(11, 11)]
  );
}

#[test]
fn single_key_value() {
  let tree = parse_frontmatter(r#"key: 1"#);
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
              (NumberLit
                " "
                "1")))
          "\n"
          "")
        "---"
        "\n")"#]]
  .assert_eq(&tree);
}

#[test]
fn multiple_key_values() {
  let tree = parse_frontmatter(
    r#"a: 1
b: 2"#,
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
              "a")
            ":"
            (YamlMappingEntryValue
              (NumberLit
                " "
                "1")))
          "\n"
          ""
          (YamlMappingEntry
            (YamlMappingEntryKey
              "b")
            ":"
            (YamlMappingEntryValue
              (NumberLit
                " "
                "2")))
          "\n"
          "")
        "---"
        "\n")"#]]
  .assert_eq(&tree);
}
