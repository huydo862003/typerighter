//! Evaluate pipeline helpers for tests

use std::collections::HashSet;
use std::thread::Builder;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::types::{Symbol, SymbolKind};
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::{make_db, make_root_node};
use crate::tests::utils::obj::render_obj;

// Evaluate and render a resource symbol to a deterministic string
pub fn render_resource(db: &TypedownDatabase, symbol: Symbol, sort_lists: bool) -> String {
  let symbol_kind = format_symbol_kind(db, symbol);
  let result = evaluate_resource(db, symbol).get();
  let value_str = match result.value(db).value.as_ref() {
    Some(obj) => render_obj(db, obj, &mut HashSet::new(), sort_lists),
    None => "none".to_string(),
  };
  let diagnostics_str = format_diagnostics(&result.value(db).diagnostics, None);
  format!(
    "symbol_kind: {symbol_kind}
value: {value_str}
{diagnostics_str}"
  )
}

// Evaluate inline YAML content as a resource symbol and render it
pub fn render_inline_resource(content: &str) -> String {
  fn render_inline_resource_inner(content: &str) -> String {
    let mut db = make_db();
    let root = make_root_node(&mut db, content);
    let symbol = file_symbol(&db, root.project, root.file)
      .get()
      .value(&db)
      .value
      .unwrap();
    render_resource(&db, symbol, false)
  }
  let owned_content = content.to_string();
  // Uses an extended stack to handle deeply recursive closures
  Builder::new()
    .stack_size(4 * 1024 * 1024)
    .spawn(move || render_inline_resource_inner(&owned_content))
    .unwrap()
    .join()
    .unwrap()
}

fn format_symbol_kind(db: &TypedownDatabase, symbol: Symbol) -> &'static str {
  let kind = &symbol.value(db).kind;
  if kind.is_asset() {
    "asset"
  } else if kind.is_resource() {
    "resource"
  } else if matches!(kind, SymbolKind::UserDefinedSchema(..)) {
    "schema"
  } else {
    "other"
  }
}
