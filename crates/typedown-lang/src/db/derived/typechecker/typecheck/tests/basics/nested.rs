use crate::tests::utils::typecheck::typecheck_file;

/* valid nested types */

#[test]
// valid PersonWithAddress with matching nested type produces no diagnostics
fn typecheck_should_produce_no_errors_for_valid_nested_type() {
  let input = "nested_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* nested type mismatch */

#[test]
// nested field with wrong type emits field-typ-mismatch
fn typecheck_should_flag_wrong_nested_field_type() {
  let input = "nested_wrong_type.td";
  let expected_output = r#"[field-typ-mismatch] Field 'street' type mismatch: expected string
[field-typ-mismatch] Field 'address' type mismatch: expected { city: string, street: string }"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
