use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// circular fref does not cause infinite recursion due to lazy evaluation
#[test]
fn circular_fref_should_not_panic() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "circular_a.td");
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
  friend: Person {
    _content: ""
    _type: type(schema Person [age, name])
    age: 25
    friend: <cycle: Person>
    name: "Bob"
  }
  name: "Alice"
}
diagnostics:
  unknown-field [40..46]: Unknown field 'friend' on type 'Person'"#
  );
}
