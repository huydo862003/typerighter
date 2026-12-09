use crate::tests::utils::typecheck::typecheck_file;

/* valid interpolation */

#[test]
// valid arithmetic in markdown body interpolation typechecks cleanly
fn typecheck_should_produce_no_errors_for_valid_arithmetic_in_body() {
  let input = "md_body_valid_arithmetic.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* operand type errors in body */

#[test]
// binary expression with wrong operand in markdown body emits operand-typ-mismatch
fn typecheck_should_flag_binary_expr_with_wrong_operand_in_body() {
  let input = "md_body_binary_wrong_operand.td";
  let expected_output = r#"[operand-typ-mismatch] Operand type mismatch for '+': expected number"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// prefix expression with wrong operand in markdown body emits operand-typ-mismatch
fn typecheck_should_flag_prefix_expr_with_wrong_operand_in_body() {
  let input = "md_body_prefix_wrong_operand.td";
  let expected_output = r#"[operand-typ-mismatch] Operand type mismatch for '-': expected number"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
