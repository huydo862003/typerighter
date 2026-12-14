use crate::syntax::diagnostic::*;
use crate::tests::utils::parse::*;

mod document;
mod frontmatter;
mod sequences_and_nesting;
mod strings_and_scalars;

pub(super) fn parse_frontmatter(input: &str) -> String {
  let full = format!(
    r#"---
{}
---
"#,
    input
  );
  let (ast, _) = parse(&full);
  let root = ast.as_node().unwrap();
  let frontmatter = &root.children()[0];
  render_tree(frontmatter)
}

pub(super) fn parse_frontmatter_with_diagnostics(input: &str) -> (String, Vec<TdDiagnostic>) {
  let full = format!(
    r#"---
{}
---
"#,
    input
  );
  let (ast, diagnostics) = parse(&full);
  let root = ast.as_node().unwrap();
  let frontmatter = &root.children()[0];
  (render_tree(frontmatter), diagnostics)
}

pub(super) fn parse_document(input: &str) -> String {
  let (ast, _) = parse_yaml_document(input);
  let root = ast.as_node().unwrap();
  let frontmatter = &root.children()[0];
  render_tree(frontmatter)
}

pub(super) fn parse_document_with_diagnostics(input: &str) -> (String, Vec<TdDiagnostic>) {
  let (ast, diagnostics) = parse_yaml_document(input);
  let root = ast.as_node().unwrap();
  let frontmatter = &root.children()[0];
  (render_tree(frontmatter), diagnostics)
}
