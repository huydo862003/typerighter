//! Markdown linter for Typedown files
//!
//! Rules (some inspired from Google's style guide):
//! - Missing alt text on images
//! - Generic link text ("click here", "here", "link")
//! - Formatting violations (specific messages per violation)
//! - Multiple H1 headings
//! - Duplicate headings
//! - Extra list indentation beyond marker width

mod headings;
mod links;
mod lists;
mod whitespace;

use crate::syntax::ast::{AstNode, MdBody};
use crate::syntax::diagnostic::TdDiagnostic;

/// Lint the markdown body of a Typedown file
pub fn lint_markdown(body: &MdBody) -> Vec<TdDiagnostic> {
  let mut diagnostics = Vec::new();

  headings::lint_headings(body, &mut diagnostics);
  headings::lint_heading_spacing(body, &mut diagnostics);
  links::lint_inline_elements(body.syntax(), &mut diagnostics);
  whitespace::lint_trailing_whitespace(body, &mut diagnostics);
  whitespace::lint_blank_line_after_frontmatter(body, &mut diagnostics);
  whitespace::lint_block_blank_lines(body, &mut diagnostics);
  whitespace::lint_consecutive_blank_lines(body, &mut diagnostics);
  lists::lint_list_indentation(body, &mut diagnostics);

  diagnostics
}

#[cfg(test)]
mod tests;
