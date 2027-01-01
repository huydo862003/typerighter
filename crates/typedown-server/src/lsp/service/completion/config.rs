use lsp_types::{CompletionItem, CompletionItemKind, CompletionParams, CompletionResponse};

use crate::core::analysis::Analysis;
use crate::core::utils::ast::node_at_offset;
use crate::core::utils::position::lsp_position_to_byte_offset;
use crate::core::utils::uri::uri_to_path;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::syntax::ast::{AstNode, YamlMappingEntry};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;

pub fn resolve_completion(
  analysis: &Analysis,
  params: CompletionParams,
) -> Option<CompletionResponse> {
  let path = uri_to_path(&params.text_document_position.text_document.uri)?;
  let rope = analysis.file_rope(&path)?;
  let offset = lsp_position_to_byte_offset(&rope, params.text_document_position.position)?;

  let db = analysis.db.as_ref();
  let project = analysis.project;
  let file = *project.value(db).files.clone().get(&path)?;

  let root = parse_file(db, project, file)
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let lookup = offset.saturating_sub(1);
  let node = node_at_offset(root, lookup)?;

  let items = if is_under_vault(&node) {
    collect_vault_field_completions()
  } else {
    collect_top_level_completions()
  };

  Some(CompletionResponse::Array(items))
}

/// Returns true if the cursor is nested inside a `vault` mapping entry value
fn is_under_vault(node: &RedNode) -> bool {
  let mut current = node.parent();
  while let Some(ref current_) = current {
    if current_.kind() == SyntaxKind::YamlMappingEntry
      && YamlMappingEntry::cast(current_.clone()).and_then(|entry| entry.key())
        == Some(typedown_types::istr::IStr::constant_vault())
    {
      return true;
    }
    current = current_.parent();
  }
  false
}

fn collect_top_level_completions() -> Vec<CompletionItem> {
  vec![make_field_item("version"), make_field_item("vault")]
}

fn collect_vault_field_completions() -> Vec<CompletionItem> {
  vec![make_field_item("root_dir")]
}

fn make_field_item(label: &str) -> CompletionItem {
  CompletionItem {
    label: label.to_string(),
    kind: Some(CompletionItemKind::FIELD),
    ..Default::default()
  }
}
