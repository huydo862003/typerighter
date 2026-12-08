use crate::tests::utils::typecheck::typecheck_file;

/* fref in markdown body */

#[test]
// fref().validField in markdown body typechecks cleanly
fn typecheck_should_produce_no_errors_for_fref_valid_field_in_body() {
  let input = "md_body_fref_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// fref().nonexistentField in markdown body emits unknown-field
fn typecheck_should_flag_unknown_field_on_fref_in_body() {
  let input = "md_body_fref_unknown_field.td";
  let expected_output = r#"[unknown-field] Unknown field 'nonexistent_field' on type 'Person'"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
