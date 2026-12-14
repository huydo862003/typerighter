use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

// string field with a single inline math expression evaluates to a concatenated string
#[test]
fn string_with_inline_math_should_concatenate_parts() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "str_with_inline_math.td");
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
  name: "The judgment $\\vdash$ holds"
}
(no diagnostics)"#
  );
}
