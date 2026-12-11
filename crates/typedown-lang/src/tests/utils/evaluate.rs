//! Evaluate pipeline helpers for tests

use std::collections::HashSet;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::types::Symbol;
use crate::tests::utils::diagnostic::render_diagnostics_section;
use crate::tests::utils::obj::render_obj;
use crate::tests::utils::typ::render_typ_result;

// Evaluate and render a resource symbol to a deterministic string
pub fn render_resource(db: &TypedownDatabase, symbol: Symbol, sort_lists: bool) -> String {
  let symbol_kind = format_symbol_kind(db, symbol);
  let result = evaluate_resource(db, symbol);
  let value_str = match result.value(db).value.clone() {
    Some(obj) => render_obj(db, &obj, &mut HashSet::new(), sort_lists),
    None => "none".to_string(),
  };
  let diagnostics_str = render_diagnostics_section(&result.value(db).diagnostics.clone());
  format!("symbol_kind: {symbol_kind}\nvalue: {value_str}\n{diagnostics_str}")
}

// Evaluate and render a schema type symbol to a deterministic string
pub fn render_evaluate_typ(db: &TypedownDatabase, symbol: Symbol) -> String {
  let result = evaluate_typ(db, symbol);
  render_typ_result(db, &result)
}

fn format_symbol_kind(db: &TypedownDatabase, symbol: Symbol) -> &'static str {
  use crate::db::types::SymbolKind;
  let kind = symbol.value(db).kind.clone();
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
