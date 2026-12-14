use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::integrations::format::format_markdown;
use typedown_lang::syntax::ast::{AstNode, SourceFile};

use crate::core::analysis::Analysis;

use crate::rpc::contract::{RpcError, RpcResult, TdFormatResult};

pub(in crate::rpc::server) fn format_file(
  analysis: &Analysis,
  file_path: &str,
) -> RpcResult<TdFormatResult> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let config = get_vault_config(db, project).get();
  let root_dir = config.value(db).root_dir.clone();
  let path = root_dir.join(file_path);

  let file = *project
    .value(db)
    .files
    .clone()
    .get(&path)
    .ok_or_else(|| RpcError::invalid_params(format!("File not found: {file_path}")))?;

  let root = parse_file(db, project, file)
    .get()
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let source_file = SourceFile::cast(root.clone())
    .ok_or_else(|| RpcError::invalid_params("Failed to parse file"))?;

  let original = root.text();
  let formatted = match source_file.body() {
    Some(body) => {
      let frontmatter = original[..body.syntax().start_offset()].to_string();
      let body_formatted = format_markdown(&body);
      // Add blank line between frontmatter and body, empty body or no frontmatter gets no separator
      let separator = if !frontmatter.is_empty() && !body_formatted.is_empty() {
        "\n"
      } else {
        ""
      };
      frontmatter + separator + &body_formatted
    }
    None => original.to_string(),
  };

  let changed = formatted != original;
  Ok(TdFormatResult {
    content: formatted,
    changed,
  })
}
