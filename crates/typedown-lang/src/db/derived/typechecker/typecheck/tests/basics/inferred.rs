use crate::tests::utils::typecheck::typecheck_file;

/* mapping without _type annotation */

#[test]
// mapping without _type infers product type, produces no diagnostics
fn typecheck_should_produce_no_errors_for_mapping_without_type() {
  let input = "literal_value.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

#[test]
// mapping with identifier value typechecks cleanly
fn typecheck_should_produce_no_errors_for_mapping_with_ident_value() {
  let input = "ident_value.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
