use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// vault.from_nodes(Person).to_list() returns the full list of matching resources
#[test]
fn vault_query_to_list_should_return_all_matching_resources() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "vault_query_to_list.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, true);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: list[Person] }) {
  _content: ""
  result: [Person {
    _content: ""
    _type: type(schema Person [age, employer, name])
    age: 17
    employer: Company {
      _content: ""
      _type: type(schema Company [country, name])
      country: "US"
      name: "Acme"
    }
    name: "Bob"
  }, Person {
    _content: ""
    _type: type(schema Person [age, employer, name])
    age: 25
    employer: Company {
      _content: ""
      _type: type(schema Company [country, name])
      country: "UK"
      name: "Globex"
    }
    name: "Carol"
  }, Person {
    _content: ""
    _type: type(schema Person [age, employer, name])
    age: 30
    employer: Company {
      _content: ""
      _type: type(schema Company [country, name])
      country: "US"
      name: "Acme"
    }
    name: "Alice"
  }]
}
diagnostics: []"#
  );
}
