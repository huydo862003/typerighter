use crate::syntax::ast::{AstNode, MdLink, MdMedia};
use crate::syntax::diagnostic::*;
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;

const GENERIC_LINK_TEXTS: &[&str] = &[
  "click here",
  "here",
  "link",
  "this",
  "read more",
  "more",
  "this link",
];

pub(super) fn lint_inline_elements(node: &RedNode, diagnostics: &mut Vec<TdDiagnostic>) {
  match node.kind() {
    SyntaxKind::MdMedia => {
      if let Some(media) = MdMedia::cast(node.clone()) {
        let alt = media
          .alt()
          .map(|text| text.value().to_string())
          .unwrap_or_default();
        if alt.trim().is_empty() {
          let (offset, len) = node.trimmed_range();
          diagnostics.push(TdDiagnosticKind::MissingAltText {}.into_warning(offset, offset + len));
        }
      }
    }
    SyntaxKind::MdLink => {
      if let Some(link) = MdLink::cast(node.clone()) {
        let text = link
          .alt()
          .map(|text| text.value().to_string())
          .unwrap_or_default();
        let lower = text.trim().to_lowercase();
        if GENERIC_LINK_TEXTS.contains(&lower.as_str()) {
          let (offset, len) = node.trimmed_range();
          diagnostics.push(
            TdDiagnosticKind::GenericLinkText {
              text: text.trim().to_string(),
            }
            .into_warning(offset, offset + len),
          );
        }
      }
    }
    _ => {}
  }

  for child in node.children() {
    lint_inline_elements(&child, diagnostics);
  }
}
