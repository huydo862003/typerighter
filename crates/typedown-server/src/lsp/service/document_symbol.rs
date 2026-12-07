//! textDocument/documentSymbol: returns headings and block IDs as LSP document symbols

use lsp_types::{
  DocumentSymbol, DocumentSymbolParams, DocumentSymbolResponse, SymbolKind as LspSymbolKind,
};
use ropey::Rope;

use typedown_lang::db::derived::file_document_symbols::{file_block_ids, file_headings};
use typedown_lang::db::types::SymbolKind;

use crate::core::analysis::Analysis;
use crate::core::utils::position::byte_offset_to_lsp_position;
use crate::core::utils::uri::uri_to_path;

pub fn resolve_document_symbols(
  analysis: &Analysis,
  params: DocumentSymbolParams,
) -> Option<DocumentSymbolResponse> {
  let db = &analysis.db;
  let project = analysis.project;

  let path = uri_to_path(&params.text_document.uri)?;
  let rope = analysis.file_rope(&path)?;
  let file = *project.files(db).get(&path)?;

  // Collect headings and block IDs with their byte offsets for sorting
  let mut entries: Vec<(usize, DocumentSymbol)> = Vec::new();

  for symbol in file_headings(db, project, file).symbols(db) {
    let SymbolKind::DocumentHeading(_, _, ref project_node, ref name, level) = symbol.kind(db)
    else {
      continue;
    };
    let (start, end) = project_node.node.trimmed_range();
    let range = byte_range_to_lsp(&rope, start, end);
    #[allow(deprecated)]
    entries.push((
      start,
      DocumentSymbol {
        name: name.clone(),
        detail: Some(format!("H{level}")),
        kind: LspSymbolKind::MODULE,
        tags: None,
        deprecated: None,
        range,
        selection_range: range,
        children: None,
      },
    ));
  }

  for symbol in file_block_ids(db, project, file).symbols(db) {
    let SymbolKind::DocumentBlockId(_, _, ref project_node, ref block_id) = symbol.kind(db) else {
      continue;
    };
    let (start, end) = project_node.node.trimmed_range();
    let range = byte_range_to_lsp(&rope, start, end);
    #[allow(deprecated)]
    entries.push((
      start,
      DocumentSymbol {
        name: format!("^{block_id}"),
        detail: None,
        kind: LspSymbolKind::KEY,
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
mod tests {
  use super::resolve_document_symbols;
  use crate::core::analysis::Analysis;
  use crate::core::utils::uri::path_to_uri;
  use lsp_types::{
    DocumentSymbolParams, DocumentSymbolResponse, PartialResultParams, TextDocumentIdentifier, Uri,
    WorkDoneProgressParams,
  };
  use std::collections::HashMap;
  use std::path::PathBuf;
  use std::sync::{Arc, Condvar, Mutex};
  use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
  use typedown_lang::db::{QueryStorage, TypedownDatabase};

  const VAULT_CONFIG: &str = r#"version: "1"
vault:
  root_dir: "."
"#;

  fn setup(path: PathBuf, content: &str) -> (Analysis, Uri) {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let uri = path_to_uri(&path, "file");
    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };
    let files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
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
          &db,
          FileHandle::Content(path, content.to_string(), FileMetadata::default()),
        ),
      ),
    ]);
    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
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

  #[test]
  fn document_symbol_headings_are_returned_as_module_symbols() {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let path = root.join("file.td");
    let content = r#"---
_type: schema
---

## Introduction

Some text.

## Conclusion

More text.
"#;
    let (analysis, uri) = setup(path, content);
    let params = make_params(uri);
    let response = resolve_document_symbols(&analysis, params);
    let Some(DocumentSymbolResponse::Nested(symbols)) = response else {
      panic!("expected document symbols, got: {response:?}");
    };
    let names: Vec<&str> = symbols.iter().map(|sym| sym.name.as_str()).collect();
    assert!(
      names.contains(&"Introduction"),
      "should include 'Introduction' heading: {names:?}"
    );
    assert!(
      names.contains(&"Conclusion"),
      "should include 'Conclusion' heading: {names:?}"
    );
  }

  #[test]
  fn document_symbol_block_ids_are_returned_as_key_symbols() {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let path = root.join("file.td");
    let content = r#"---
_type: schema
---

A paragraph. ^first-block

Another paragraph. ^second-block
"#;
    let (analysis, uri) = setup(path, content);
    let params = make_params(uri);
    let response = resolve_document_symbols(&analysis, params);
    let Some(DocumentSymbolResponse::Nested(symbols)) = response else {
      panic!("expected document symbols, got: {response:?}");
    };
    let names: Vec<&str> = symbols.iter().map(|sym| sym.name.as_str()).collect();
    assert!(
      names.contains(&"^first-block"),
      "should include '^first-block': {names:?}"
    );
    assert!(
      names.contains(&"^second-block"),
      "should include '^second-block': {names:?}"
    );
  }

  #[test]
  fn document_symbol_empty_file_returns_none() {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let path = root.join("file.td");
    let content = r#"---
_type: schema
---
"#;
    let (analysis, uri) = setup(path, content);
    let params = make_params(uri);
    let response = resolve_document_symbols(&analysis, params);
    assert!(
      response.is_none(),
      "file with no headings or block IDs should return None"
    );
  }
}
