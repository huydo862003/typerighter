use super::parse_frontmatter;
use crate::syntax::diagnostic::*;
use crate::tests::utils::parse::*;

/* frontmatter structure */

// Empty frontmatter body produces minimal tree
#[test]
fn parse_frontmatter_should_produce_minimal_tree_when_empty() {
  let tree = parse_frontmatter(r#""#);
  assert_eq!(
    tree,
    r#"(YamlFrontmatter
  ""
  "---"
  "\n"
  "\n"
  ""
  "---"
  "\n")"#
  );
}

// Missing closing marker emits MissingFrontmatterMarker diagnostic
#[test]
fn parse_frontmatter_should_emit_diagnostic_when_closing_marker_missing() {
  let full = r#"---
key: 1
"#;
  let (ast, diagnostics) = parse(full);
  let root = ast.as_node().unwrap();
  let frontmatter = &root.children()[0];
  let tree = render_tree(frontmatter);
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
        (NumberLit
          " "
          "1"))))
  "\n"
  (Error
    ""))"#
  );
  assert_eq!(
    diagnostics,
    vec![TdDiagnosticKind::MissingFrontmatterMarker {}.into_error(11, 11)]
  );
}

// Single key-value frontmatter produces the full mapping tree
#[test]
fn parse_frontmatter_should_produce_mapping_tree_with_single_key_value() {
  let tree = parse_frontmatter(r#"key: 1"#);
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
        (NumberLit
          " "
          "1")))
    "\n"
    "")
  "---"
  "\n")"#
  );
}

// Multiple key-value pairs produce sequential entries
#[test]
fn parse_frontmatter_should_produce_mapping_tree_with_multiple_key_values() {
  let tree = parse_frontmatter(
    r#"a: 1
b: 2"#,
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
  "\n")"#
  );
}
