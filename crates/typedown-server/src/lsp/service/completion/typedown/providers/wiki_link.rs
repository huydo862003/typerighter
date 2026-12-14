//! Note name and container name completions inside `[[...]]` wiki links

use lsp_types::{CompletionItem, CompletionItemKind};
use typedown_lang::db::derived::get_component_contract::get_component_contract;
use typedown_lang::db::utils::{is_content_file, pascal_to_kebab};

use crate::lsp::service::utils::cursor::CursorContext;

/// Completions for the target part of `[[<cursor>]]`:
/// suggests vault note names and container component names.
pub(super) fn complete_target(ctx: &CursorContext) -> Option<Vec<CompletionItem>> {
  let mut items = vec![];

  // Note name completions from all vault files
  for path in ctx.project.value(ctx.db).files.clone().keys() {
    if !is_content_file(path) {
      continue;
    }
    let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
      continue;
    };
    items.push(CompletionItem {
      label: stem.to_string(),
      kind: Some(CompletionItemKind::FILE),
      detail: path.to_str().map(|path_str| path_str.to_string()),
      ..Default::default()
    });
  }

  // Container component name completions (user might want [[component{}]])
  if let Some(contract_file) = ctx.project.value(ctx.db).custom_component_contract {
    let contract = get_component_contract(ctx.db, contract_file).get();
    for entry in contract.value(ctx.db).entries.clone() {
      items.push(CompletionItem {
        label: pascal_to_kebab(&entry.name),
        kind: Some(CompletionItemKind::MODULE),
        detail: Some(format!("component ({})", entry.source)),
        ..Default::default()
      });
    }
  }

  (!items.is_empty()).then_some(items)
}
