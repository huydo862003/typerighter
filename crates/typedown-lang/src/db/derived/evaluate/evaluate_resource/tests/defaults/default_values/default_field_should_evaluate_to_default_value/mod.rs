use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// missing field with a default value evaluates to the default at runtime
#[test]
fn default_field_should_evaluate_to_default_value() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "default_resource.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: DefaultValid {
  _content: ""
  _type: type(schema DefaultValid [count, status])
  count: 0
  status: "draft"
}
diagnostics: []"#
  );
}
