use lsp_types::{RenameFilesParams, WorkspaceEdit};
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::resolution_index::references;
use typedown_lang::db::types::SymbolKind;
use typedown_lang::db::utils::is_typ_file;

use crate::core::analysis::Analysis;
use crate::core::utils::uri::uri_to_path;
use crate::lsp::service::rename_symbol::utils::{build_workspace_edit, collect_reference_edits};

use std::collections::BTreeMap;
use std::path::PathBuf;

use lsp_types::TextEdit;

/// Handle workspace/willRenameFiles: update references when files are renamed via explorer
pub fn will_rename_files(analysis: &Analysis, params: RenameFilesParams) -> Option<WorkspaceEdit> {
  let db = analysis.db.as_ref();
  let project = analysis.project;
  let root_dir = get_vault_config(db, project).value(db).root_dir.clone();
  let mut all_edits: BTreeMap<PathBuf, Vec<TextEdit>> = BTreeMap::new();

  for file_rename in &params.files {
    let Some(old_uri) = file_rename.old_uri.parse::<lsp_types::Uri>().ok() else {
      continue;
    };
    let Some(new_uri) = file_rename.new_uri.parse::<lsp_types::Uri>().ok() else {
      continue;
    };
    let Some(old_path) = uri_to_path(&old_uri) else {
      continue;
    };
    let Some(new_path) = uri_to_path(&new_uri) else {
      continue;
    };

    let Some(file) = project.value(db).files.clone().get(&old_path).copied() else {
      continue;
    };
    let Some(symbol) = file_symbol(db, project, file).value(db).value else {
      continue;
    };

    // Schema rename: ensure new path stays inside a _types directory
    if matches!(symbol.value(db).kind, SymbolKind::UserDefinedSchema(_, _))
      && !is_typ_file(&new_path)
    {
      continue;
    }

    let new_stem = new_path
      .file_stem()
      .and_then(|stem| stem.to_str())
      .unwrap_or_default();

    let references = references(db, project, symbol);
    let edits = collect_reference_edits(analysis, &references, new_stem, &new_path, &root_dir);
    for (path, file_edits) in edits {
      all_edits.entry(path).or_default().extend(file_edits);
    }
  }

  build_workspace_edit(analysis, all_edits, vec![])
}

#[cfg(test)]
mod tests;
