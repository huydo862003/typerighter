use crate::syntax::ast::{AstNode, MdBody};
use crate::syntax::diagnostic::*;

pub(super) fn lint_trailing_whitespace(body: &MdBody, diagnostics: &mut Vec<TdDiagnostic>) {
  let source = body.syntax().text();
  let source = source.as_str();
  let body_offset = body.syntax().start_offset();

  let mut position = 0;
  while position < source.len() {
    let line_end = source[position..]
      .find('\n')
      .map_or(source.len(), |index| position + index);
    let line = &source[position..line_end];
    let content = line.strip_suffix('\r').unwrap_or(line);
    if content != content.trim_end() {
      let offset = body_offset + position;
      diagnostics
        .push(TdDiagnosticKind::TrailingWhitespace {}.into_warning(offset, offset + content.len()));
    }
    position = line_end + 1;
  }
}

pub(super) fn lint_blank_line_after_frontmatter(
  body: &MdBody,
  diagnostics: &mut Vec<TdDiagnostic>,
) {
  if body.syntax().start_offset() == 0 {
    return;
  }
  let text = body.syntax().text();
  let text = text.as_str();
  if text.trim().is_empty() {
    return;
  }
  if !text.starts_with('\n') {
    let (offset, len) = body.syntax().trimmed_range();
    diagnostics
      .push(TdDiagnosticKind::BlankLineAfterFrontmatter {}.into_warning(offset, offset + len));
  }
}

pub(super) fn lint_block_blank_lines(body: &MdBody, diagnostics: &mut Vec<TdDiagnostic>) {
  let source = body.syntax().text();
  let source = source.as_str();
  let body_offset = body.syntax().start_offset();
  let blocks: Vec<_> = body.block_elements().collect();

  for (index, block) in blocks.iter().enumerate() {
    let node = block.syntax();
    let (trimmed_offset, trimmed_len) = node.trimmed_range();
    let rel_start = node.start_offset().saturating_sub(body_offset);

    if index > 0 && rel_start > 0 {
      let before = &source[..rel_start];
      if !before.trim().is_empty() && !before.ends_with("\n\n") {
        diagnostics.push(
          TdDiagnosticKind::BlockBlankLine {}
            .into_warning(trimmed_offset, trimmed_offset + trimmed_len),
        );
      }
    }
  }
}

pub(super) fn lint_consecutive_blank_lines(body: &MdBody, diagnostics: &mut Vec<TdDiagnostic>) {
  let source = body.syntax().text();
  let source = source.as_str();
  let body_offset = body.syntax().start_offset();

  let mut consecutive_newlines = 0;
  for (index, char) in source.char_indices() {
    if char == '\n' {
      consecutive_newlines += 1;
      if consecutive_newlines == 3 {
        diagnostics.push(
          TdDiagnosticKind::ConsecutiveBlankLines {}
            .into_warning(body_offset + index, body_offset + index + 1),
        );
      }
    } else {
      consecutive_newlines = 0;
    }
  }
}
