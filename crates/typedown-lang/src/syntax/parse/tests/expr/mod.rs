use crate::syntax::diagnostic::*;
use crate::syntax::syntax_kind::SyntaxKind;
use crate::tests::utils::parse::*;

mod calls_and_indexing;
mod closure_diagnostics;
mod closures;
mod error_recovery;
mod literals;
mod operators_and_precedence;

pub(super) fn parse_expr(input: &str) -> String {
  let program = format!(
    "---
key: {}
---
",
    input
  );

  let (ast, diagnostics) = parse(&program);
  assert!(
    diagnostics.is_empty(),
    "valid expression should produce zero diagnostics, got: {diagnostics:?}"
  );
  let root = ast.as_node().unwrap();

  // Extract the fronmatter as we inject expressions inside the frontmatter
  let frontmatter = root.children()[0].as_node().unwrap();

  // Find the BlockMapping `key: ...`
  let mapping = frontmatter
    .children()
    .iter()
    .find(|child| child.is_node() && child.as_node().unwrap().kind() == SyntaxKind::YamlMapping)
    .expect("Expected BlockMapping in frontmatter");

  // Find the `key: ...` entry
  let entry = mapping
    .as_node()
    .unwrap()
    .children()
    .iter()
    .find(|child| {
      child.is_node() && child.as_node().unwrap().kind() == SyntaxKind::YamlMappingEntry
    })
    .expect("Expected MappingEntry in BlockMapping")
    .as_node()
    .unwrap();

  // Find the last node child which should be the value expression
  let value = entry
    .children()
    .iter()
    .rev()
    .find(|child| child.is_node())
    .expect("Expected value in mapping entry");

  render_tree(value)
}

pub(super) fn parse_expr_with_diagnostics(input: &str) -> (String, Vec<TdDiagnostic>) {
  let full = format!(
    "---
key: {}
---
",
    input
  );
  let (ast, diagnostics) = parse(&full);
  let root = ast.as_node().unwrap();
  let frontmatter = root.children()[0].as_node().unwrap();
  let mapping = frontmatter
    .children()
    .iter()
    .find(|child| child.is_node() && child.as_node().unwrap().kind() == SyntaxKind::YamlMapping)
    .expect("Expected BlockMapping in frontmatter");
  let entry = mapping
    .as_node()
    .unwrap()
    .children()
    .iter()
    .find(|child| {
      child.is_node() && child.as_node().unwrap().kind() == SyntaxKind::YamlMappingEntry
    })
    .expect("Expected MappingEntry in BlockMapping")
    .as_node()
    .unwrap();
  let value = entry
    .children()
    .iter()
    .rev()
    .find(|child| child.is_node())
    .expect("Expected value in mapping entry");
  let tree = render_tree(value);
  (tree, diagnostics)
}
