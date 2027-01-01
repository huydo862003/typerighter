// Inlay hints for fref() calls, showing the target's _label after the call
use lsp_types::{InlayHint, InlayHintKind, InlayHintLabel, InlayHintParams};

use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::types::Project;
use typedown_lang::syntax::ast::StringLit;
use typedown_lang::syntax::ast::{AstNode, CallExpr};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;

use crate::core::analysis::Analysis;
use crate::core::utils::position::byte_offset_to_lsp_position;
use crate::core::utils::uri::uri_to_path;
use crate::lsp::service::utils::symbol::get_resource_label;

pub fn resolve_inlay_hints(analysis: &Analysis, params: InlayHintParams) -> Option<Vec<InlayHint>> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let path = uri_to_path(&params.text_document.uri)?;
  let file = *project.value(db).files.clone().get(&path)?;
  let rope = analysis.file_rope(&path)?;
  let root = parse_file(db, project, file).value(db).ast.node.clone();

  let mut hints = Vec::new();
  collect_fref_hints(db, project, &root, &rope, &mut hints);
  Some(hints)
}

fn collect_fref_hints(
  db: &TypedownDatabase,
  project: Project,
  node: &RedNode,
  rope: &ropey::Rope,
  hints: &mut Vec<InlayHint>,
) {
  if node.kind() == SyntaxKind::CallExpr
    && let Some(hint) = build_fref_hint(db, project, node, rope)
  {
    hints.push(hint);
    return;
  }

  for child in node.children() {
    collect_fref_hints(db, project, &child, rope, hints);
  }
}

fn build_fref_hint(
  db: &TypedownDatabase,
  project: Project,
  call_node: &RedNode,
  rope: &ropey::Rope,
) -> Option<InlayHint> {
  let callee = call_node.children().next()?;
  if typedown_lang::syntax::ast::IdentLit::cast(callee)?.value()
    != Some(typedown_types::istr::IStr::constant_fref())
  {
    return None;
  }

  let call = CallExpr::cast(call_node.clone())?;
  let path_string = call.args().into_iter().next().and_then(|arg| {
    StringLit::cast(arg.syntax().clone()).and_then(|string| string.plain_value())
  })?;

  let config = get_vault_config(db, project);
  let root_dir = &config.value(db).root_dir;
  let target_path = root_dir.join(path_string.as_str());
  let target_file = *project.value(db).files.get(&target_path)?;
  let symbol = file_symbol(db, project, target_file).value(db).value?;
  let label = get_resource_label(db, symbol)?;

  let end_offset = call_node.end_offset();
  let position = byte_offset_to_lsp_position(rope, end_offset);

  Some(InlayHint {
    position,
    label: InlayHintLabel::String(label),
    kind: Some(InlayHintKind::PARAMETER),
    text_edits: None,
    tooltip: None,
    padding_left: Some(true),
    padding_right: None,
    data: None,
  })
}

#[cfg(test)]
mod tests;
