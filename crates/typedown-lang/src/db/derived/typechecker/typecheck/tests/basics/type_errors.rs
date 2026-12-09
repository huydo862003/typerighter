use crate::tests::utils::typecheck::typecheck_file;

/* unresolved schema */

#[test]
// _type references a non-existent schema name
fn typecheck_should_flag_unresolved_schema() {
  let input = "unresolved_type.td";
  let expected_output = r#"[unresolved-schema] Cannot resolve type ' NonExistent'"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* valid schema */

#[test]
// valid Person with correct field types produces no diagnostics
fn typecheck_should_produce_no_errors_for_valid_person() {
  let input = "valid_person.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* field type mismatch */

#[test]
// field with wrong type emits field-typ-mismatch
fn typecheck_should_flag_wrong_field_type() {
  let input = "wrong_field_type.td";
  let expected_output = r#"[field-typ-mismatch] Field 'name' type mismatch: expected string"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
