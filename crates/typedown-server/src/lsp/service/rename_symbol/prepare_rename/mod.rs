use lsp_types::{PrepareRenameResponse, TextDocumentPositionParams};

use crate::core::analysis::Analysis;
use crate::core::utils::{position::lsp_position_to_byte_offset, uri::uri_to_path};
use crate::lsp::service::rename_symbol::utils::{
  block_id_at_offset, heading_at_offset, reference_link_label_range,
};
use crate::lsp::service::utils::symbol::find_symbol_at_cursor;

pub fn prepare_rename(
  analysis: &Analysis,
  params: TextDocumentPositionParams,
) -> Option<PrepareRenameResponse> {
  let project = analysis.project;

  // Locate the file of the rename request
  let path = uri_to_path(&params.text_document.uri)?;
  let file = *project
    .value(analysis.db.as_ref())
    .files
    .clone()
    .get(&path)?;
  let rope = analysis.file_rope(&path)?;

  // Locate the offset of the rename request
  let editor_position = params.position;
  let offset = lsp_position_to_byte_offset(&rope, editor_position)?;

  // Find the symbol that is requested a rename + qualifying information
  if let Some(range) =
    reference_link_label_range(analysis.db.as_ref(), project, file, &rope, offset)
  {
    return Some(PrepareRenameResponse::Range(range));
  }

  if let Some((_symbol, range)) =
    heading_at_offset(analysis.db.as_ref(), project, file, &rope, offset)
  {
    return Some(PrepareRenameResponse::Range(range));
  }

  if let Some((_symbol, range)) =
    block_id_at_offset(analysis.db.as_ref(), project, file, &rope, offset)
  {
    return Some(PrepareRenameResponse::Range(range));
  }

  let rename_symbol = find_symbol_at_cursor(analysis.db.as_ref(), project, file, offset)?;

  Some(PrepareRenameResponse::Range(rename_symbol.get_range(&rope)))
}

#[cfg(test)]
mod tests;
