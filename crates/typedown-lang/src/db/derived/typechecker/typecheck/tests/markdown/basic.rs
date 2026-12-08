use crate::tests::utils::typecheck::typecheck_file;

/* math values */

#[test]
// math field value typechecks cleanly
fn typecheck_should_produce_no_errors_for_math_field_value() {
  let input = "valid_math.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// string with inline math typechecks cleanly
fn typecheck_should_produce_no_errors_for_string_with_inline_math() {
  let input = "math_in_string.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// string with multiple inline math expressions typechecks cleanly
fn typecheck_should_produce_no_errors_for_string_with_multiple_inline_math() {
  let input = "math_mixed_string.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// math-only string value used as math field typechecks cleanly
fn typecheck_should_produce_no_errors_for_math_only_string_value() {
  let input = "math_only_string.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* markdown body */

#[test]
// markdown body with interpolation typechecks cleanly
fn typecheck_should_produce_no_errors_for_markdown_body_with_interpolation() {
  let input = "valid_markdown.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* date and time fields */

#[test]
// date/time fields accepting quoted ISO strings typecheck cleanly
fn typecheck_should_produce_no_errors_for_date_time_fields_with_strings() {
  let input = "valid_event.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
