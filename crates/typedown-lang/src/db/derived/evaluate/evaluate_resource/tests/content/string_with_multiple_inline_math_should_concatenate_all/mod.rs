use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// string field with multiple inline math expressions evaluates to a concatenated string
#[test]
fn string_with_multiple_inline_math_should_concatenate_all() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "str_with_multiple_math.td");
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
  age: 25
  name: "If $\\Gamma \\vdash J$ and $\\Gamma \\vdash K$ then both hold"
}
diagnostics: []"#
  );
}
