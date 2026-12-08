use crate::tests::utils::typecheck::typecheck_file;

/* list sum */

#[test]
// value matching string | number union accepted in list
fn typecheck_should_produce_no_errors_for_valid_list_sum() {
  let input = "valid_list_sum.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// value not matching any member of list sum emits diagnostics
fn typecheck_should_flag_invalid_list_sum() {
  let input = "invalid_list_sum.td";
  let expected_output =
    r#"[field-typ-mismatch] Field 'tags' type mismatch: expected string | number"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

/* dict sum */

#[test]
// value matching dict union type accepted
fn typecheck_should_produce_no_errors_for_valid_dict_sum() {
  let input = "valid_dict_sum.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// value not matching dict sum emits diagnostics
fn typecheck_should_flag_invalid_dict_sum() {
  let input = "invalid_dict_sum.td";
  let expected_output = r#"[field-typ-mismatch] Field 'author' type mismatch: expected string
[field-typ-mismatch] Field 'metadata' type mismatch: expected { author: string, version: number }"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

/* mixed union */

#[test]
// mixed union accepts string member
fn typecheck_should_produce_no_errors_for_mixed_union_with_string() {
  let input = "mixed_union_string.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// mixed union accepts literal member
fn typecheck_should_produce_no_errors_for_mixed_union_with_literal() {
  let input = "mixed_union_literal.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// mixed union accepts number member
fn typecheck_should_produce_no_errors_for_mixed_union_with_number() {
  let input = "mixed_union_number.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// mixed union rejects boolean (not a member)
fn typecheck_should_flag_invalid_value_for_mixed_union() {
  let input = "mixed_union_invalid.td";
  let expected_output =
    r#"[field-typ-mismatch] Field 'value' type mismatch: expected string | number | "special""#;
  let output = typecheck_file("typecheck/narrow_vault", input);
  assert_eq!(output, expected_output);
}
