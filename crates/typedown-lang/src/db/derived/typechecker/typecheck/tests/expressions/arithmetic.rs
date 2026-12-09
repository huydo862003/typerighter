use crate::tests::utils::typecheck::typecheck_file;

/* unary operators */

#[test]
// unary minus on number typechecks cleanly
fn typecheck_should_produce_no_errors_for_valid_prefix_expr() {
  let input = "unary_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// unary minus on non-number emits operand-typ-mismatch
fn typecheck_should_flag_prefix_expr_with_wrong_operand_type() {
  let input = "unary_wrong_type.td";
  let expected_output = r#"[operand-typ-mismatch] Operand type mismatch for '-': expected number"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* binary operators */

#[test]
// binary addition of two numbers typechecks cleanly
fn typecheck_should_produce_no_errors_for_valid_binary_expr() {
  let input = "binary_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// binary addition with non-number operand emits operand-typ-mismatch
fn typecheck_should_flag_binary_expr_with_wrong_operand_type() {
  let input = "binary_wrong_type.td";
  let expected_output = r#"[operand-typ-mismatch] Operand type mismatch for '+': expected number"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// binary expression in schema number field typechecks cleanly
fn typecheck_should_produce_no_errors_for_binary_expr_in_schema_field() {
  let input = "binary_schema_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// binary expression with wrong operand type in schema field emits operand-typ-mismatch
fn typecheck_should_flag_binary_expr_with_wrong_operand_in_schema_field() {
  let input = "binary_schema_wrong_operand.td";
  let expected_output = r#"[operand-typ-mismatch] Operand type mismatch for '+': expected number"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// binary result assigned to wrong field type emits field-typ-mismatch
fn typecheck_should_flag_binary_result_assigned_to_wrong_field_type() {
  let input = "binary_schema_wrong_field_type.td";
  let expected_output = r#"[field-typ-mismatch] Field 'name' type mismatch: expected string"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* parenthesized expressions */

#[test]
// parenthesized expression in schema field typechecks cleanly
fn typecheck_should_produce_no_errors_for_paren_expr_in_schema_field() {
  let input = "paren_schema_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// nested parenthesized binary expression typechecks cleanly
fn typecheck_should_produce_no_errors_for_nested_paren_binary_expr() {
  let input = "nested_binary_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// nested parenthesized binary with wrong operand emits operand-typ-mismatch
fn typecheck_should_flag_nested_paren_binary_with_wrong_operand() {
  let input = "nested_binary_wrong.td";
  let expected_output = r#"[operand-typ-mismatch] Operand type mismatch for '+': expected number"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* unary in schema field */

#[test]
// unary minus in schema number field typechecks cleanly
fn typecheck_should_produce_no_errors_for_unary_expr_in_schema_field() {
  let input = "unary_schema_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
