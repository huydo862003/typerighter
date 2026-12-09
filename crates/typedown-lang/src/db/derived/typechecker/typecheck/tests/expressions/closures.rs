use crate::tests::utils::typecheck::typecheck_file;

/* closure self reference */

#[test]
// closure referencing self typechecks cleanly
fn typecheck_should_produce_no_errors_for_closure_with_self_ref() {
  let input = "closure_self_ref.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
