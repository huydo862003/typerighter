use super::{parse_document, parse_document_with_diagnostics, parse_frontmatter};

/* bare yaml document parsing */

// Empty document produces empty frontmatter node
#[test]
fn parse_yaml_document_should_produce_empty_node_when_empty() {
  let tree = parse_document("");
  assert_eq!(tree, "(YamlFrontmatter)");
}

// Simple mapping document parses without diagnostics and produces mapping node
#[test]
fn parse_yaml_document_should_produce_mapping_for_simple_key_value() {
  let (tree, diagnostics) = parse_document_with_diagnostics(
    r"key: value
",
  );
  assert!(
    diagnostics.is_empty(),
    "unexpected diagnostics: {diagnostics:?}"
  );
  assert!(
    tree.contains("YamlMapping"),
    "should contain a mapping: {tree}"
  );
  assert!(
    tree.contains("YamlMappingEntry"),
    "should contain entries: {tree}"
  );
  assert!(tree.contains(r#""key""#), "should contain key: {tree}");
  assert!(tree.contains(r#""value""#), "should contain value: {tree}");
}

// Nested mapping document parses correctly
#[test]
fn parse_yaml_document_should_support_nested_mapping() {
  let (tree, diagnostics) = parse_document_with_diagnostics(
    r#"site:
  title: "My Site"
  description: "A description"
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "unexpected diagnostics: {diagnostics:?}"
  );
  assert!(
    tree.contains(r#""site""#),
    "should contain site key: {tree}"
  );
  assert!(
    tree.contains(r#""My Site""#),
    "should contain title value: {tree}"
  );
}

// Bare document and frontmatter-wrapped document produce structurally equivalent trees
#[test]
fn parse_yaml_document_should_match_frontmatter_structure() {
  let input = r#"version: "1.0.0"
repo: "https://github.com/test"
"#;

  let bare_tree = parse_document(input);
  let fm_tree = parse_frontmatter(input);

  assert!(bare_tree.contains("YamlMapping"), "bare: {bare_tree}");
  assert!(fm_tree.contains("YamlMapping"), "frontmatter: {fm_tree}");
  assert!(
    bare_tree.contains(r#""version""#),
    "bare should have version: {bare_tree}"
  );
  assert!(
    fm_tree.contains(r#""version""#),
    "frontmatter should have version: {fm_tree}"
  );
}
