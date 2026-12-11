use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// schema file placed outside _types is treated as a resource and evaluates to a TdSchemaTyp
#[test]
fn schema_in_content_dir_should_be_resource_symbol() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "schema_in_content.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: type(schema anonymous [title])
diagnostics:
  field-typ-mismatch [32..55]: Field 'properties' type mismatch: expected dict[string, SchemaProperty] | null"#
  );
}
