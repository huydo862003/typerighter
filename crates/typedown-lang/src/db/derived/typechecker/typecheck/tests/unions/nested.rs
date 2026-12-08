use crate::tests::utils::typecheck::typecheck_file;

/* nested product */

#[test]
// valid nested product type typechecks cleanly
fn typecheck_should_produce_no_errors_for_valid_nested_product() {
  let input = "nested_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// nested product with wrong field type emits diagnostics
fn typecheck_should_flag_nested_product_with_wrong_field_type() {
  let input = "nested_wrong_type.td";
  let expected_output = r#"[field-typ-mismatch] Field 'street' type mismatch: expected string
[field-typ-mismatch] Field 'address' type mismatch: expected { city: string, street: string }"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

/* fref in union field */

#[test]
// fref value matching a narrower union field typechecks cleanly
fn typecheck_should_produce_no_errors_for_fref_matching_narrower_union_field() {
  let input = "article_fref_status.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

/* contrived union combinations */

#[test]
// contrived valid file with complex union typechecks cleanly
fn typecheck_should_produce_no_errors_for_contrived_valid_union() {
  let input = "contrived_valid.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// contrived file with wrong literal number emits diagnostics
fn typecheck_should_flag_contrived_wrong_literal_number() {
  let input = "contrived_wrong_literal.td";
  let expected_output = r#"[field-typ-mismatch] Field 'literal_num' type mismatch: expected 42"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// contrived file missing required nested field emits diagnostics
fn typecheck_should_flag_contrived_missing_required_nested_field() {
  let input = "contrived_missing_required.td";
  let expected_output = r#"[missing-required-field] Missing required field 'required_field'
[field-typ-mismatch] Field 'nested_with_optional' type mismatch: expected { optional_field: number | null, required_field: string }"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// contrived file with literal number in mixed union typechecks cleanly
fn typecheck_should_produce_no_errors_for_contrived_mixed_literal_number() {
  let input = "contrived_mixed_num.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// contrived file with literal bool in mixed union typechecks cleanly
fn typecheck_should_produce_no_errors_for_contrived_mixed_literal_bool() {
  let input = "contrived_mixed_bool.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}
