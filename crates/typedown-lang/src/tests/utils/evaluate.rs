//! Evaluate pipeline helpers for tests

use std::collections::HashSet;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::types::{File, Project, Symbol};
use crate::tests::utils::diagnostic::render_diagnostics_section;
use crate::tests::utils::obj::render_obj;
use crate::tests::utils::typ::render_typ_result;

// Evaluate and render a resource symbol to a deterministic string
pub fn render_resource(db: &TypedownDatabase, symbol: Symbol, sort_lists: bool) -> String {
  let symbol_kind = format_symbol_kind(db, symbol);
  let result = evaluate_resource(db, symbol);
  let value_str = match result.value(db) {
    Some(obj) => render_obj(db, &obj, &mut HashSet::new(), sort_lists),
    None => "none".to_string(),
  };
  let diagnostics_str = render_diagnostics_section(&result.diagnostics(db));
  format!("symbol_kind: {symbol_kind}\nvalue: {value_str}\n{diagnostics_str}")
}

// Evaluate and render a schema type symbol to a deterministic string
pub fn render_evaluate_typ(db: &TypedownDatabase, symbol: Symbol) -> String {
  let result = evaluate_typ(db, symbol);
  render_typ_result(db, &result)
}

// Resolve a file to its symbol in a project
pub fn file_to_symbol(db: &TypedownDatabase, project: Project, file: File) -> Option<Symbol> {
  file_symbol(db, project, file).value(db)
}

fn format_symbol_kind(db: &TypedownDatabase, symbol: Symbol) -> &'static str {
  use crate::db::types::SymbolKind;
  let kind = symbol.kind(db);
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
