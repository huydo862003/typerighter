use crate::tests::utils::typecheck::typecheck_file;

/* user-defined type references */

#[test]
// schema with bare user type reference (no list wrapper) typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_bare_user_type_ref() {
  let input = "_types/WithBareRef.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// schema with self-referential field typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_self_ref() {
  let input = "_types/SelfRef.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// schema with list[UserType] property typechecks cleanly
fn typecheck_should_produce_no_errors_for_schema_with_list_of_user_type() {
  let input = "_types/WithRefList.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* circular references */

#[test]
// circular schema definition (A references B, B references A) typechecks cleanly
fn typecheck_should_produce_no_errors_for_circular_schema() {
  let input = "_types/CircularA.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// content file with circular fref typechecks cleanly
fn typecheck_should_produce_no_errors_for_content_with_circular_fref() {
  let input = "circular_ref.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
