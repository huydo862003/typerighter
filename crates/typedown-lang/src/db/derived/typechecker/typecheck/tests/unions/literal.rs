use crate::tests::utils::typecheck::typecheck_file;

/* literal union types */

#[test]
// content matching a literal string union typechecks cleanly
fn typecheck_should_produce_no_errors_for_valid_literal_type_value() {
  let input = "valid_status.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// content not matching a literal string union emits field-typ-mismatch
fn typecheck_should_flag_invalid_literal_type_value() {
  let input = "invalid_status.td";
  let expected_output = r#"[field-typ-mismatch] Field 'state' type mismatch: expected "draft""#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* postfix optional (T?) */

#[test]
// content file using schema with postfix optional fields typechecks cleanly
fn typecheck_should_produce_no_errors_for_content_with_postfix_optional_schema() {
  let input = "with_postfix_optional.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* pipe union (A | B) */

#[test]
// content matching a pipe union type typechecks cleanly
fn typecheck_should_produce_no_errors_for_valid_pipe_union_value() {
  let input = "valid_pipe_union.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// content not matching any member of a pipe union emits diagnostics
fn typecheck_should_flag_invalid_pipe_union_value() {
  let input = "invalid_pipe_union.td";
  let expected_output = r#"[field-typ-mismatch] Field 'status' type mismatch: expected "archived" | "draft" | "published"
[element-typ-mismatch] Element type mismatch: expected "backend" | "devops" | "frontend"
[field-typ-mismatch] Field 'tags' type mismatch: expected list["backend" | "devops" | "frontend"]"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
