use lsp_types::{
  SemanticToken, SemanticTokenModifier, SemanticTokenType, SemanticTokens, SemanticTokensParams,
  SemanticTokensResult,
};
use ropey::Rope;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;

use crate::core::analysis::Analysis;
use crate::core::utils::ast::ident_is_typ_reference;
use crate::core::utils::position::byte_offset_to_lsp_position;
use crate::core::utils::uri::uri_to_path;

pub fn list_token_typs() -> Vec<SemanticTokenType> {
  vec![SemanticTokenType::TYPE]
}

fn get_token_typ_index(token_typ: &SemanticTokenType) -> u32 {
  list_token_typs()
    .iter()
    .position(|typ| typ == token_typ)
    .expect("token type not in legend") as u32
}

// TODO: recompute incrementally in the future
pub fn resolve_semantic_tokens_full(
  analysis: &Analysis,
  params: SemanticTokensParams,
) -> Option<SemanticTokensResult> {
  // Resolve file
  let path = uri_to_path(&params.text_document.uri)?;
  let rope = analysis.file_rope(&path)?;
  let db = analysis.db.as_ref();
  let project = analysis.project;
  let file = *project.value(db).files.clone().get(&path)?;

  // Collect tokens from the AST
  let root = parse_file(db, project, file)
    .get()
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let mut raw: Vec<(usize, usize, SemanticTokenType, u32)> = Vec::new();
  collect_tokens(root, &mut raw);

  // Delta-encode and return
  let data = delta_encode(raw, &rope);
  Some(SemanticTokensResult::Tokens(SemanticTokens {
    result_id: None,
    data,
  }))
}

// Push a span only if it has non-zero length
fn emit(
  node: &RedNode,
  token_typ: SemanticTokenType,
  modifiers: u32,
  out: &mut Vec<(usize, usize, SemanticTokenType, u32)>,
) {
  let length = node.text_len();
  if length > 0 {
    out.push((node.start_offset(), length, token_typ, modifiers));
  }
}

// Walk the AST and collect (offset, length, type, modifiers) spans for all highlighted regions
fn collect_tokens(node: RedNode, out: &mut Vec<(usize, usize, SemanticTokenType, u32)>) {
  if !node.is_token() {
    for child in node.children() {
      collect_tokens(child, out);
    }
    return;
  }
  if let Some(token_typ) = classify_token(&node) {
    emit(&node, token_typ, 0, out);
  }
}

pub fn list_token_modifiers() -> Vec<SemanticTokenModifier> {
  vec![]
}

fn classify_token(node: &RedNode) -> Option<SemanticTokenType> {
  match node.kind() {
    SyntaxKind::Ident if ident_is_typ_reference(node) => Some(SemanticTokenType::TYPE),
    _ => None,
  }
}

// LSP tokens are encoded as deltas: each token's line and column are relative to the previous token, not absolute
fn delta_encode(
  raw: Vec<(usize, usize, SemanticTokenType, u32)>,
  rope: &Rope,
) -> Vec<SemanticToken> {
  let mut result = Vec::with_capacity(raw.len());
  let mut previous_line = 0u32;
  let mut previous_start = 0u32;

  for (offset, length, token_typ, modifiers) in raw {
    // Convert char offset to line/character position
    let position = byte_offset_to_lsp_position(rope, offset);
    let line = position.line;
    let start = position.character;

    // Compute deltas relative to the previous token
    let delta_line = line - previous_line;
    let delta_start = if delta_line == 0 {
      start - previous_start
    } else {
      start
    };

    result.push(SemanticToken {
      delta_line,
      delta_start,
      length: length as u32,
      token_type: get_token_typ_index(&token_typ),
      token_modifiers_bitset: modifiers,
    });

    previous_line = line;
    previous_start = start;
  }

  result
}

#[cfg(test)]
mod tests;
