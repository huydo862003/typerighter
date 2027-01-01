use super::super::resolve_document_symbols;
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
use lsp_types::{
  DocumentSymbol, DocumentSymbolParams, DocumentSymbolResponse, PartialResultParams,
  SymbolKind as LspSymbolKind, TextDocumentIdentifier, Uri, WorkDoneProgressParams,
};
use rustc_hash::FxHashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
use typedown_lang::db::{QueryStorage, TypedownDatabase};

/* Fixtures */

const VAULT_CONFIG: &str = r#"version: "1"
vault:
  root_dir: "."
"#;

/* Setup Helpers */

fn setup(content: &str) -> (Analysis, Uri) {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let path = root.join("file.td");
  let uri = path_to_uri(&path, "file");
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let files = FxHashMap::from_iter([
    (
      root.join("typedown.yaml"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("typedown.yaml"),
          VAULT_CONFIG.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(path, content.to_string(), FileMetadata::default()),
      ),
    ),
  ]);
  let project = Project::new(&mut db, root, files, None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );
  (analysis, uri)
}

fn make_params(uri: Uri) -> DocumentSymbolParams {
  DocumentSymbolParams {
    text_document: TextDocumentIdentifier { uri },
    work_done_progress_params: WorkDoneProgressParams::default(),
    partial_result_params: PartialResultParams::default(),
  }
}

fn format_symbol_kind(kind: LspSymbolKind) -> String {
  if kind == LspSymbolKind::MODULE {
    "MODULE".to_string()
  } else if kind == LspSymbolKind::KEY {
    "KEY".to_string()
  } else {
    format!("{kind:?}")
  }
}

fn append_symbol_lines(symbol: &DocumentSymbol, indent: usize, lines: &mut Vec<String>) {
  let prefix = "  ".repeat(indent);
  let detail_suffix = symbol
    .detail
    .as_ref()
    .map(|detail| format!(" ({detail})"))
    .unwrap_or_default();
  lines.push(format!(
    "{prefix}[{}] {}{} [{}:{}-{}:{}]",
    format_symbol_kind(symbol.kind),
    symbol.name,
    detail_suffix,
    symbol.range.start.line,
    symbol.range.start.character,
    symbol.range.end.line,
    symbol.range.end.character,
  ));
  if let Some(children) = &symbol.children {
    for child in children {
      append_symbol_lines(child, indent + 1, lines);
    }
  }
}

/* Snapshot Serializer */

// Resolve document symbols for content and serialize them hierarchically
pub(super) fn get_document_symbols_snapshot(content: &str) -> String {
  let (analysis, uri) = setup(content);
  let Some(response) = resolve_document_symbols(&analysis, make_params(uri)) else {
    return "NONE".to_string();
  };

  let mut lines = Vec::new();
  match response {
    DocumentSymbolResponse::Nested(symbols) => {
      for symbol in &symbols {
        append_symbol_lines(symbol, 0, &mut lines);
      }
    }
    DocumentSymbolResponse::Flat(symbols) => {
      for symbol in &symbols {
        lines.push(format!(
          "[{}] {} [{}:{}-{}:{}]",
          format_symbol_kind(symbol.kind),
          symbol.name,
          symbol.location.range.start.line,
          symbol.location.range.start.character,
          symbol.location.range.end.line,
          symbol.location.range.end.character,
        ));
      }
    }
  }

  if lines.is_empty() {
    "NONE".to_string()
  } else {
    lines.join("\n")
  }
}
