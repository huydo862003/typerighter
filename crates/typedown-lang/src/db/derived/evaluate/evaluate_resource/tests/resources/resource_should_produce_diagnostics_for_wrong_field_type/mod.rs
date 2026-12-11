use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// field value that does not match the declared schema type produces diagnostics
#[test]
fn resource_should_produce_diagnostics_for_wrong_field_type() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "wrong_field_type.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: Person {
  _content: ""
  _type: type(schema Person [age, name])
  age: 30
  name: 42
}
diagnostics:
  field-typ-mismatch [24..26]: Field 'name' type mismatch: expected string"#
  );
}
