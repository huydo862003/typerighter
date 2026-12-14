use lsp_types::{DocumentFormattingParams, TextEdit};
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::integrations::format::format_markdown;
use typedown_lang::syntax::ast::{AstNode, SourceFile};

use crate::core::analysis::Analysis;
use crate::core::utils::position::byte_offset_to_lsp_position;
use crate::core::utils::uri::uri_to_path;

pub fn format_document(
  analysis: &Analysis,
  params: DocumentFormattingParams,
) -> Option<Vec<TextEdit>> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let path = uri_to_path(&params.text_document.uri)?;
  let file = *project.value(db).files.clone().get(&path)?;
  let rope = analysis.file_rope(&path)?;

  let root = parse_file(db, project, file)
    .get()
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let source_file = SourceFile::cast(root)?;
  let body = source_file.body()?;

  let body_formatted = format_markdown(&body);
  // Add blank line between frontmatter and body, schemaless files get no leading newline
  let formatted = if source_file.frontmatter().is_some() && !body_formatted.is_empty() {
    format!("\n{body_formatted}")
  } else {
    body_formatted
  };

  // Replace the entire body range with the formatted text
  let body_node = body.syntax();
  let start = body_node.start_offset();
  let end = (start + body_node.text_len()).min(rope.len_bytes());

  let range = lsp_types::Range {
    start: byte_offset_to_lsp_position(&rope, start),
    end: byte_offset_to_lsp_position(&rope, end),
  };

  Some(vec![TextEdit {
    range,
    new_text: formatted,
  }])
}
