use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// valid resource with _type produces an object with the declared fields
#[test]
fn resource_should_evaluate_declared_fields() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: Person {
  _content: ""
  _type: type(Person)
  age: 30
  name: "Alice"
}
(no diagnostics)"#
  );
}
