use crate::tests::utils::typecheck::typecheck_file;

/* string indexing */

#[test]
// string literal indexing does not produce not-indexable diagnostic
fn typecheck_should_produce_no_errors_for_string_literal_indexing() {
  let input = "str_literal_index.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
