use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// _content builtin field is injected from the markdown body and evaluates to a string
#[test]
fn content_field_should_contain_markdown_body() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "md_with_content.td");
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
  _content: "Hello world\n"
  _type: type(Person)
  age: 30
  name: "Alice"
}
(no diagnostics)"#
  );
}
