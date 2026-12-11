use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_relative_vault;

// math field evaluates to TdMathObj with the correct LaTeX value
#[test]
fn math_field_should_evaluate_to_math_obj() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "valid_math_eval.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: Formula {
  _content: ""
  _type: type(schema Formula [formula])
  formula: math("E = mc^2")
}
diagnostics: []"#
  );
}
