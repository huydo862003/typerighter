use crate::tests::utils::typecheck::typecheck_file;

/* valid default expressions */

#[test]
// default expression with correct type typechecks cleanly
fn typecheck_should_produce_no_errors_for_valid_default_expr() {
  let input = "_types/DefaultExprValid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file(file!(), "typecheck_vault", input);
  assert_eq!(output, expected_output);
}

/* invalid default expressions */

#[test]
// default expression result assigned to wrong field type emits field-typ-mismatch
fn typecheck_should_flag_default_expr_with_wrong_field_type() {
  let input = "_types/DefaultExprInvalid.td";
  let expected_output = r#"[field-typ-mismatch] Field 'default' type mismatch: expected string"#;
  let output = typecheck_file(file!(), "typecheck_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// default expression body with operand mismatch emits operand-typ-mismatch
fn typecheck_should_flag_default_expr_body_with_wrong_operand() {
  let input = "_types/DefaultExprBodyInvalid.td";
  let expected_output = r#"[operand-typ-mismatch] Operand type mismatch for '+': expected number"#;
  let output = typecheck_file(file!(), "typecheck_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// default literal value with wrong type emits field-typ-mismatch
fn typecheck_should_flag_default_literal_with_wrong_type() {
  let input = "_types/DefaultInvalid.td";
  let expected_output = r#"[field-typ-mismatch] Field 'default' type mismatch: expected string"#;
  let output = typecheck_file(file!(), "my_vault", input);
  assert_eq!(output, expected_output);
}
