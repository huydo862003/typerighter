use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::types::{BuiltinSchemaKind, Symbol, SymbolKind};
use crate::tests::utils::fixture::make_db;
use crate::tests::utils::typ::format_typ_result;

/* builtin schema symbol */

// evaluating the builtin schema symbol returns the schema meta type with no diagnostics
#[test]
fn builtin_schema_symbol_should_return_schema_meta_typ() {
  let db = make_db();
  let symbol = Symbol::new(&db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::Schema));
  let result = evaluate_typ(&db, symbol).get();
  let output = format_typ_result(&db, &result);
  assert_eq!(
    output,
    r#"type: schema
diagnostics: (none)"#
  );
}
