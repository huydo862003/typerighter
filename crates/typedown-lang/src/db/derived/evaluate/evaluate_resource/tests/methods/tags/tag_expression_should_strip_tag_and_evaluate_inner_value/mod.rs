use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// tag expression like !str "Alice" strips the tag and evaluates the inner value
#[test]
fn tag_expression_should_strip_tag_and_evaluate_inner_value() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "tag_expr.td");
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
[field-typ-mismatch] Field 'name' type mismatch: expected string
[field-typ-mismatch] Field 'age' type mismatch: expected number"#
  );
}
