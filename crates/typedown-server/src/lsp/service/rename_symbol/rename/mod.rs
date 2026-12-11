use std::path::{Path, PathBuf};

use lsp_types::{RenameParams, WorkspaceEdit};
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::referee::referee;
use typedown_lang::db::derived::name_resolver::resolution_index::references;
use typedown_lang::db::types::{ProjectRedNode, SymbolKind};
use typedown_lang::db::utils::is_content_file;
use typedown_lang::syntax::ast::AstNode;

use crate::core::analysis::Analysis;
use crate::core::utils::position::lsp_position_to_byte_offset;
use crate::core::utils::uri::uri_to_path;
use crate::lsp::service::rename_symbol::utils::{
  block_id_at_offset, build_workspace_edit, collect_reference_edits, collect_wiki_fragment_edits,
  heading_at_offset, rename_reference_link_label,
};
use crate::lsp::service::utils::symbol::{CursorSymbol, find_symbol_at_cursor, symbol_file_path};

pub fn rename(analysis: &Analysis, params: RenameParams) -> Option<WorkspaceEdit> {
  let db = analysis.db.as_ref();
  let project = analysis.project;
  let new_name = params.new_name.trim();

  // Locate the file and offset of the rename request
  let path = uri_to_path(&params.text_document_position.text_document.uri)?;
  let file = *project.value(db).files.clone().get(&path)?;
  let rope = analysis.file_rope(&path)?;
  let offset = lsp_position_to_byte_offset(&rope, params.text_document_position.position)?;

  if let Some(edit) = rename_reference_link_label(
    db,
    project,
    file,
    &params.text_document_position.text_document.uri,
    &rope,
    offset,
    new_name,
  ) {
    return Some(edit);
  }

  // Rename a heading: update the heading text and all wiki link fragments
  if let Some((symbol, heading_range)) = heading_at_offset(db, project, file, &rope, offset) {
    return rename_heading_or_block_id(analysis, &path, heading_range, symbol, new_name, new_name);
  }

  // Rename a block ID: update the `^id` definition and all wiki link fragments
  if let Some((symbol, id_range)) = block_id_at_offset(db, project, file, &rope, offset) {
    let fragment_text = format!("^{}", new_name);
    return rename_heading_or_block_id(analysis, &path, id_range, symbol, new_name, &fragment_text);
  }

  // Find the renameable symbol at the cursor (fref or ident)
  let rename_symbol = find_symbol_at_cursor(db, project, file, offset)?;

  // Resolve to the underlying symbol
  let symbol = match &rename_symbol {
    CursorSymbol::MdLinkUrl { target_file, .. } => {
      file_symbol(db, project, *target_file).value(db).value?
    }
    _ => {
      let syntax = match &rename_symbol {
        CursorSymbol::Fref { call_node } => call_node.syntax().clone(),
        CursorSymbol::Identifier { ident_node } => ident_node.syntax().clone(),
        CursorSymbol::MdLinkUrl { .. } => unreachable!(),
      };
      referee(db, ProjectRedNode::new(project, file, syntax))
        .value(db)
        .value?
    }
  };

  // Builtins cannot be renamed
  if matches!(
    symbol.value(db).kind.clone(),
    SymbolKind::BuiltinMacro(_) | SymbolKind::BuiltinSchema(_)
  ) {
    return None;
  }

  let old_path = symbol_file_path(db, symbol)?;
  let root_dir = get_vault_config(db, project).value(db).root_dir.clone();

  // Compute new file path and identifier stem based on rename kind
  let (new_path, new_stem) = match &rename_symbol {
    CursorSymbol::Fref { .. } | CursorSymbol::MdLinkUrl { .. } => {
      compute_fref_target(new_name, &root_dir)
    }
    CursorSymbol::Identifier { .. } => compute_ident_target(db, new_name, symbol, &old_path)?,
  };

  // Collect text edits for all references + file rename
  let references = references(db, project, symbol);
  let edits = collect_reference_edits(analysis, &references, &new_stem, &new_path, &root_dir);

  build_workspace_edit(analysis, edits, vec![(old_path, new_path)])
}

/// Build a WorkspaceEdit that renames a heading or block ID in its definition file and
/// updates the fragment text in all wiki links that reference the symbol.
///
/// `def_range` is the LSP range of the definition text to replace.
/// `def_new_text` is what to put in the definition (the new name without `^`).
/// `fragment_new_text` is what goes into wiki link fragment slots (e.g. "^new-id" for block IDs).
fn rename_heading_or_block_id(
  analysis: &Analysis,
  def_path: &Path,
  def_range: lsp_types::Range,
  symbol: typedown_lang::db::types::Symbol,
  def_new_text: &str,
  fragment_new_text: &str,
) -> Option<WorkspaceEdit> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  // Edit for the definition itself
  let definition_edit = lsp_types::TextEdit {
    range: def_range,
    new_text: def_new_text.to_string(),
  };

  // Edits for all wiki link fragment references
  let all_references = references(db, project, symbol);
  let mut edits_by_path = collect_wiki_fragment_edits(analysis, &all_references, fragment_new_text);

  // Merge definition edit into the edits map
  edits_by_path
    .entry(def_path.to_path_buf())
    .or_default()
    .push(definition_edit);

  build_workspace_edit(analysis, edits_by_path, vec![])
}

fn compute_fref_target(new_name: &str, root_dir: &Path) -> (PathBuf, String) {
  let new_path = Path::new(new_name);
  // Check extension on filename only, not the full path (e.g. "v2.0/file" has no extension)
  let has_extension = new_path
    .file_name()
    .and_then(|name| Path::new(name).extension())
    .is_some();
  let absolute = if has_extension {
    root_dir.join(new_name)
  } else {
    root_dir.join(format!("{}.td", new_name))
  };
  let stem = new_path
    .file_stem()
    .and_then(|stem| stem.to_str())
    .unwrap_or(new_name)
    .to_string();
  (absolute, stem)
}

fn compute_ident_target(
  db: &typedown_lang::db::TypedownDatabase,
  new_name: &str,
  symbol: typedown_lang::db::types::Symbol,
  old_path: &Path,
) -> Option<(PathBuf, String)> {
  let new_path = Path::new(new_name);
  let has_extension = new_path
    .file_name()
    .and_then(|name| Path::new(name).extension())
    .is_some();
  let is_schema = matches!(
    symbol.value(db).kind.clone(),
    SymbolKind::UserDefinedSchema(_, _)
  );
  // Schemas must have a content file extension
  if is_schema && has_extension && !is_content_file(new_path) {
    return None;
  }
  let stem = if has_extension {
    new_path
      .file_stem()
      .and_then(|stem| stem.to_str())
      .unwrap_or(new_name)
  } else {
    new_name
  };
  if is_schema && stem.contains('/') {
    return None;
  }
  let filename = if has_extension {
    new_name.to_string()
  } else {
    format!("{}.td", new_name)
  };
  let absolute = old_path.parent()?.join(filename);
  Some((absolute, stem.to_string()))
}

#[cfg(test)]
mod tests;
