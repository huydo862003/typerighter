use lsp_types::{CompletionItem, CompletionItemKind, InsertTextFormat};

use typedown_lang::db::derived::icon::ICON_ENTRIES;

use crate::lsp::service::utils::cursor::CursorContext;

pub(super) fn complete(ctx: &CursorContext) -> Vec<CompletionItem> {
  let node = &ctx.node;
  let text = node.text();

  // Determine what prefix the user has typed after `:`
  let filter_prefix = if node.kind() == typedown_lang::syntax::syntax_kind::SyntaxKind::MdEmoji {
    // Already a valid :name:, extract the name
    let text_str = text.as_str();
    text_str[1..text_str.len() - 1].to_string()
  } else if node.kind() == typedown_lang::syntax::syntax_kind::SyntaxKind::MdSymbol && text == ":" {
    String::new()
  } else {
    // User is typing the name after `:`
    text.to_string()
  };

  ICON_ENTRIES
    .iter()
    .filter(|entry| filter_prefix.is_empty() || entry.name.starts_with(&filter_prefix))
    .map(|entry| CompletionItem {
      label: format!(":{}:", entry.name),
      detail: Some(entry.emoji.to_string()),
      kind: Some(CompletionItemKind::TEXT),
      filter_text: Some(format!(":{}", entry.name)),
      insert_text: Some(format!("{}:", entry.name)),
      insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
      ..Default::default()
    })
    .collect()
}
