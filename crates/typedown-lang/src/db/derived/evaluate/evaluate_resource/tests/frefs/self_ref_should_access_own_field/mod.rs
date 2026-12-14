use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// self.field accesses a field on the current resource object
#[test]
fn self_ref_should_access_own_field() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "self_ref.td");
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
  result: "Alice"
}
[unknown-field] Unknown field 'result' on type 'Person'"#
  );
}
