use crate::syntax::diagnostic::*;
use crate::tests::utils::parse::*;

mod blockquotes;
mod blocks;
mod comment;
mod container_blocks;
mod container_props;
mod error_recovery;
mod footnotes;
mod headings;
mod highlight;
mod inline;
mod links_and_media;
mod lists;
mod loose_lists;
mod obsidian_callouts;
mod reference_links;
mod tables;
mod wiki_links;

pub(super) fn parse_body(input: &str) -> String {
  let full_input = format!(
    "---
---
{}",
    input
  );
  let (ast, diagnostics) = parse(&full_input);
  assert!(
    diagnostics.is_empty(),
    "valid input should produce zero diagnostics, got: {diagnostics:?}"
  );
  render_tree(&ast)
}

pub(super) fn parse_body_with_diagnostics(input: &str) -> (String, Vec<TdDiagnostic>) {
  let full_input = format!(
    "---
---
{}",
    input
  );
  let (ast, diagnostics) = parse(&full_input);
  (render_tree(&ast), diagnostics)
}
