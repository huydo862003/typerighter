use crate::tests::utils::typecheck::typecheck_file;

/* internal/partial files */

#[test]
// internal file in _partials/ infers as product type with no errors
fn typecheck_should_produce_no_errors_for_internal_file() {
  let input = "_partials/colors.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
