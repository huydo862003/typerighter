use crate::tests::utils::typecheck::typecheck_file;

/* fields with defaults can be omitted */

#[test]
// content file omitting a field with a default value typechecks cleanly
fn typecheck_should_produce_no_errors_when_default_field_is_omitted() {
  let input = "default_field_omitted.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// content file omitting a computed field typechecks cleanly
fn typecheck_should_produce_no_errors_when_computed_field_is_omitted() {
  let input = "computed_field_omitted.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
