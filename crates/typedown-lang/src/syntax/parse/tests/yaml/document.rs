use super::{parse_document, parse_document_with_diagnostics, parse_frontmatter};
use expect_test::expect;

#[test]
fn document_empty() {
  let tree = parse_document("");
  expect![["(YamlFrontmatter)"]].assert_eq(&tree);
}

#[test]
fn document_simple_mapping() {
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

#[test]
fn document_nested_mapping() {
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

#[test]
fn document_matches_frontmatter_structure() {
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
