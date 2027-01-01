use std::collections::BTreeMap;

use crate::syntax::ast::{AstNode, MdBody, MdHeading};
use crate::syntax::diagnostic::*;
use crate::syntax::syntax_kind::SyntaxKind;

pub(super) fn lint_headings(body: &MdBody, diagnostics: &mut Vec<TdDiagnostic>) {
  let mut h1_count = 0;
  let mut seen_headings: BTreeMap<String, usize> = BTreeMap::new();

  for block in body.block_elements() {
    if block.syntax().kind() != SyntaxKind::MdHeading {
      continue;
    }
    let Some(heading) = MdHeading::cast(block.syntax().clone()) else {
      continue;
    };

    let level = heading.level();
    let text = heading_text(&heading);
    let (offset, len) = heading.syntax().trimmed_range();

    if level == 1 {
      h1_count += 1;
      if h1_count > 1 {
        diagnostics.push(TdDiagnosticKind::MultipleH1 {}.into_warning(offset, offset + len));
      }
    }

    if let Some(&first_offset) = seen_headings.get(&text) {
      if first_offset != offset {
        diagnostics.push(
          TdDiagnosticKind::DuplicateHeading { text: text.clone() }
            .into_warning(offset, offset + len),
        );
      }
    } else {
      seen_headings.insert(text, offset);
    }
  }
}

fn heading_text(heading: &MdHeading) -> String {
  let text = heading.syntax().text();
  let trimmed = text.as_str().trim();
  let hash_count = trimmed.chars().take_while(|char| *char == '#').count();
  trimmed[hash_count..].trim().to_string()
}

pub(super) fn lint_heading_spacing(body: &MdBody, diagnostics: &mut Vec<TdDiagnostic>) {
  for block in body.block_elements() {
    if block.syntax().kind() != SyntaxKind::MdHeading {
      continue;
    }
    let text = block.syntax().text();
    let trimmed = text.as_str().trim();
    let hash_count = trimmed.chars().take_while(|char| *char == '#').count();
    if hash_count == 0 {
      continue;
    }
    let after_hashes = &trimmed[hash_count..];
    if !after_hashes.is_empty() && !after_hashes.starts_with(' ') {
      let (offset, len) = block.syntax().trimmed_range();
      diagnostics.push(TdDiagnosticKind::HeadingMissingSpace {}.into_warning(offset, offset + len));
    } else if after_hashes.starts_with("  ") {
      let (offset, len) = block.syntax().trimmed_range();
      diagnostics.push(TdDiagnosticKind::HeadingExtraSpaces {}.into_warning(offset, offset + len));
    }
  }
}
