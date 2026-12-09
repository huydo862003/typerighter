use crate::tests::utils::typecheck::typecheck_file;

/* comparison operators */

#[test]
// comparison expression is valid schemaless
fn typecheck_should_produce_no_errors_for_comparison_expr() {
  let input = "comparison_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// comparison with null is valid
fn typecheck_should_produce_no_errors_for_comparison_with_null() {
  let input = "comparison_null.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// null compared to null is valid
fn typecheck_should_produce_no_errors_for_null_null_comparison() {
  let input = "comparison_null_null.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* logical operators */

#[test]
// logical operators with boolean comparison operands typecheck cleanly
fn typecheck_should_produce_no_errors_for_logical_with_boolean_operands() {
  let input = "logical_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// logical operators with non-boolean operands emit operand-typ-mismatch
fn typecheck_should_flag_logical_expr_with_non_boolean_operands() {
  let input = "logical_wrong_operand.td";
  let expected_output = r#"[operand-typ-mismatch] Operand type mismatch for '&&': expected boolean
[operand-typ-mismatch] Operand type mismatch for '&&': expected boolean"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
