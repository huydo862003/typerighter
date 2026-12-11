use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// computed field that accesses another field evaluates to the correct value
#[test]
fn computed_field_should_evaluate_field_access() {
  let (db, project, file) =
    load_relative_vault(file!(), "fixture", "computed_field_access_resource.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: ComputedFieldAccess {
  _content: ""
  _type: type(schema ComputedFieldAccess [fullName])
  firstName: "Alice"
  fullName: "Alice Smith"
  lastName: "Smith"
}
diagnostics:
  unknown-field [31..40]: Unknown field 'firstName' on type 'ComputedFieldAccess'
  unknown-field [50..58]: Unknown field 'lastName' on type 'ComputedFieldAccess'"#
  );
}
