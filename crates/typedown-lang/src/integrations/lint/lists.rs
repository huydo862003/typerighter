use crate::syntax::ast::{AstNode, MdBody, MdBulletList, MdOrderedList};
use crate::syntax::diagnostic::*;
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;

pub(super) fn lint_list_indentation(body: &MdBody, diagnostics: &mut Vec<TdDiagnostic>) {
  walk_list_indentation(body.syntax(), diagnostics);
}

fn walk_list_indentation(node: &RedNode, diagnostics: &mut Vec<TdDiagnostic>) {
  for child in node.children() {
    match child.kind() {
      SyntaxKind::MdBulletList => {
        if let Some(list) = MdBulletList::cast(child.clone()) {
          for item in list.items() {
            check_extra_indent(&item.syntax().clone(), diagnostics, 2, "-");
            walk_list_indentation(&item.syntax().clone(), diagnostics);
          }
        }
      }
      SyntaxKind::MdOrderedList => {
        if let Some(list) = MdOrderedList::cast(child.clone()) {
          for item in list.items() {
            let number_text = item
              .index()
              .map(|index| index.to_string())
              .unwrap_or_default();
            let marker_width = number_text.len() + 2;
            let marker = format!("{}.", number_text);
            check_extra_indent(&item.syntax().clone(), diagnostics, marker_width, &marker);
            walk_list_indentation(&item.syntax().clone(), diagnostics);
          }
        }
      }
      _ => {
        walk_list_indentation(&child, diagnostics);
      }
    }
  }
}

// Flag extra whitespace between MdPrefix and nested block content
fn check_extra_indent(
  item_node: &RedNode,
  diagnostics: &mut Vec<TdDiagnostic>,
  marker_width: usize,
  marker: &str,
) {
  let children: Vec<_> = item_node.children().collect();
  for window in children.windows(2) {
    if window[0].kind() == SyntaxKind::MdPrefix && window[1].kind() == SyntaxKind::Whitespace {
      let extra = window[1].text().len();
      let (offset, len) = window[1].trimmed_range();
      diagnostics.push(
        TdDiagnosticKind::ListItemIndentation {
          expected: marker_width,
          found: marker_width + extra,
          marker: marker.to_string(),
        }
        .into_warning(offset, offset + len),
      );
    }
  }
}
