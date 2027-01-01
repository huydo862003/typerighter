use super::super::{list_token_typs, resolve_semantic_tokens_full};
use crate::core::analysis::Analysis;
use crate::core::utils::uri::path_to_uri;
use lsp_types::{
  PartialResultParams, SemanticTokensParams, SemanticTokensResult, TextDocumentIdentifier,
  WorkDoneProgressParams,
};
use ropey::Rope;
use rustc_hash::FxHashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
use typedown_lang::db::{QueryStorage, TypedownDatabase};

/* Snapshot Serializer */

// Resolve full semantic tokens and decode delta positions into absolute token snapshots
pub(super) fn get_semantic_tokens_snapshot(content: &str) -> String {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let path = root.join("file.td");
  let uri = path_to_uri(&path, "file");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let file = File::new(
    &mut db,
    FileHandle::Content(path.clone(), content.to_string(), FileMetadata::default()),
  );
  let project = Project::new(&mut db, root, FxHashMap::from_iter([(path, file)]), None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(FxHashMap::default()),
    Arc::new(FxHashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  let params = SemanticTokensParams {
    text_document: TextDocumentIdentifier { uri },
    work_done_progress_params: WorkDoneProgressParams::default(),
    partial_result_params: PartialResultParams::default(),
  };

  let Some(SemanticTokensResult::Tokens(tokens)) = resolve_semantic_tokens_full(&analysis, params)
  else {
    return "NONE".to_string();
  };

  if tokens.data.is_empty() {
    return "NONE".to_string();
  }

  let legend = list_token_typs();
  let rope = Rope::from_str(content);
  let mut current_line = 0u32;
  let mut current_start = 0u32;
  let mut lines = Vec::with_capacity(tokens.data.len());

  for token in &tokens.data {
    current_line += token.delta_line;
    current_start = if token.delta_line == 0 {
      current_start + token.delta_start
    } else {
      token.delta_start
    };

    let line_char = rope.line_to_char(current_line as usize);
    let start_char = line_char + current_start as usize;
    let end_char = start_char + token.length as usize;
    let slice: String = rope.slice(start_char..end_char).into();
    let token_type = legend
      .get(token.token_type as usize)
      .map(|entry| entry.as_str())
      .unwrap_or("unknown");

    lines.push(format!(
      "[{}:{} len={}] {} {:?}",
      current_line, current_start, token.length, token_type, slice
    ));
  }

  lines.join("\n")
}
