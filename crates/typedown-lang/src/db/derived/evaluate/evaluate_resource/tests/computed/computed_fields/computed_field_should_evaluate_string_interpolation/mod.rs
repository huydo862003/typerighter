use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// computed field using string interpolation evaluates to the concatenated value
#[test]
fn computed_field_should_evaluate_string_interpolation() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "computed_resource.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: ComputedValid {
  _content: ""
  _type: type(ComputedValid)
  firstName: "Alice"
  fullName: "Alice Smith"
  lastName: "Smith"
}
[unknown-field] Unknown field 'firstName' on type 'ComputedValid'
[unknown-field] Unknown field 'lastName' on type 'ComputedValid'"#
  );
}
