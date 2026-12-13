use crate::tests::utils::typecheck::typecheck_file;

/* computed field type validation */

#[test]
// computed field with correct return type typechecks cleanly
fn typecheck_should_produce_no_errors_for_valid_computed_body() {
  let input = "_types/ComputedBodyValid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file(file!(), "typecheck_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// computed field with vault query typechecks cleanly
fn typecheck_should_produce_no_errors_for_computed_vault_query() {
  let input = "_types/ComputedVaultQuery.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file(file!(), "my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// computed field with wrong return type emits field-typ-mismatch
fn typecheck_should_flag_computed_field_with_wrong_return_type() {
  let input = "_types/ComputedWrongReturn.td";
  let expected_output = r#"[field-typ-mismatch] Field 'computed' type mismatch: expected fn(ComputedWrongReturn) -> number"#;
  let output = typecheck_file(file!(), "typecheck_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// computed body with operand type mismatch emits operand-typ-mismatch
fn typecheck_should_flag_computed_body_with_wrong_operand_type() {
  let input = "_types/ComputedBodyInvalid.td";
  let expected_output = r#"[operand-typ-mismatch] Operand type mismatch for '+': expected number"#;
  let output = typecheck_file(file!(), "typecheck_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// computed body referencing unknown field emits unknown-field
fn typecheck_should_flag_computed_body_referencing_unknown_field() {
  let input = "_types/ComputedBodyUnknownField.td";
  let expected_output = r#"[unknown-field] Unknown field 'nonexistent' on type 'ComputedBodyUnknownField'
[unknown-field] Unknown field 'nonexistent' on type 'ComputedBodyUnknownField'
[unknown-field] Unknown field 'nonexistent' on type 'ComputedBodyUnknownField'"#;
  let output = typecheck_file(file!(), "typecheck_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// computed body with wrong argument count emits wrong-arg-count
fn typecheck_should_flag_computed_body_with_wrong_arg_count() {
  let input = "_types/ComputedBodyWrongArgCount.td";
  let expected_output = r#"[wrong-arg-count] Wrong number of arguments: expected 0, got 2"#;
  let output = typecheck_file(file!(), "typecheck_vault", input);
  assert_eq!(output, expected_output);
}
