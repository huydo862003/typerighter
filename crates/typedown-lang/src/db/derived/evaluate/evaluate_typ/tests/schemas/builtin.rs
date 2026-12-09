use super::super::utils::render_builtin_schema_typ;
use crate::db::types::BuiltinSchemaKind;

/* builtin schema symbol */

// evaluating the builtin schema symbol returns the schema meta type with no diagnostics
#[test]
fn builtin_schema_symbol_should_return_schema_meta_typ() {
  let output = render_builtin_schema_typ(BuiltinSchemaKind::Schema);
  assert_eq!(
    output,
    r#"typ: schema
diagnostics: []"#
  );
}
