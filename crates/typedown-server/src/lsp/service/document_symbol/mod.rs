//! textDocument/documentSymbol: returns headings and block IDs as LSP document symbols

use lsp_types::{
  DocumentSymbol, DocumentSymbolParams, DocumentSymbolResponse, SymbolKind as LspSymbolKind,
};
use ropey::Rope;

use typedown_lang::db::derived::name_resolver::file_document_symbols::file_document_symbols;
use typedown_lang::db::types::SymbolKind;

use crate::core::analysis::Analysis;
use crate::core::utils::position::byte_offset_to_lsp_position;
use crate::core::utils::uri::uri_to_path;

pub fn resolve_document_symbols(
  analysis: &Analysis,
  params: DocumentSymbolParams,
) -> Option<DocumentSymbolResponse> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let path = uri_to_path(&params.text_document.uri)?;
  let rope = analysis.file_rope(&path)?;
  let file = *project.value(db).files.clone().get(&path)?;

  let mut entries: Vec<(usize, DocumentSymbol)> = Vec::new();

  for symbol in file_document_symbols(db, project, file) {
    let (name, detail, lsp_kind, start, end) = match symbol.value(db).kind.clone() {
      SymbolKind::DocumentHeading(_, _, ref node, ref name, level) => {
        let (start, end) = node.node.trimmed_range();
        (
          name.clone(),
          Some(format!("H{level}")),
          LspSymbolKind::MODULE,
          start,
          end,
        )
      }
      SymbolKind::DocumentBlockId(_, _, ref node, ref block_id) => {
        let (start, end) = node.node.trimmed_range();
        (format!("^{block_id}"), None, LspSymbolKind::KEY, start, end)
      }
      _ => continue,
    };
    let range = byte_range_to_lsp(&rope, start, end);
    #[allow(deprecated)]
    entries.push((
      start,
      DocumentSymbol {
        name,
        detail,
        kind: lsp_kind,
        tags: None,
        deprecated: None,
        range,
        selection_range: range,
        children: None,
      },
    ));
  }

  if entries.is_empty() {
    return None;
  }

  entries.sort_by_key(|(offset, _)| *offset);
  let symbols = entries.into_iter().map(|(_, sym)| sym).collect();

  Some(DocumentSymbolResponse::Nested(symbols))
}

fn byte_range_to_lsp(rope: &Rope, start: usize, end: usize) -> lsp_types::Range {
  lsp_types::Range {
    start: byte_offset_to_lsp_position(rope, start),
    end: byte_offset_to_lsp_position(rope, end),
  }
}

#[cfg(test)]
mod tests;
