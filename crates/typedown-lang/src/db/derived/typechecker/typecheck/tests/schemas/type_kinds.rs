use crate::tests::utils::typecheck::typecheck_file;

/* list types */

#[test]
// schema with list[string] property definition typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_list_type() {
  let input = "_types/WithListType.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* optional fields */

#[test]
// schema with optional (T | null) field typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_optional_field() {
  let input = "_types/WithOptional.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// schema with postfix ? optional (string?) typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_postfix_optional() {
  let input = "_types/WithPostfixOptional.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* union types */

#[test]
// schema with pipe union type (A | B) typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_pipe_union() {
  let input = "_types/WithPipeUnion.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// schema with explicit union type typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_union_type() {
  let input = "_types/WithUnion.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* nested and literal types */

#[test]
// schema with inline nested type definition typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_nested_type() {
  let input = "_types/WithNestedType.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// schema with literal string type (e.g. "draft" | "published") typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_literal_type() {
  let input = "_types/WithLiteralType.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// schema with explicit _type tag field typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_explicit_type_tag() {
  let input = "_types/WithExplicitTypeTag.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
