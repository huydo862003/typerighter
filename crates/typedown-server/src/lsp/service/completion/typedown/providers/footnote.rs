use lsp_types::{CompletionItem, CompletionItemKind};
use typedown_lang::db::derived::name_resolver::file_document_symbols::file_document_symbols;
use typedown_lang::db::types::SymbolKind;

use crate::lsp::service::utils::cursor::CursorContext;

pub(super) fn complete_label(ctx: &CursorContext) -> Option<Vec<CompletionItem>> {
  let items: Vec<CompletionItem> = file_document_symbols(ctx.db, ctx.project, ctx.file)
    .iter()
    .filter_map(|symbol| {
      if let SymbolKind::DocumentFootnoteDefinition(_, _, _, ref label) =
        symbol.value(ctx.db).kind.clone()
      {
        Some(CompletionItem {
          label: label.to_string(),
          kind: Some(CompletionItemKind::REFERENCE),
          detail: Some("footnote".to_string()),
          ..Default::default()
        })
      } else {
        None
      }
    })
    .collect();
  (!items.is_empty()).then_some(items)
}
