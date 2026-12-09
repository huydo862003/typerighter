use crate::tests::utils::typecheck::typecheck_file;

/* valid imports */

#[test]
// file with _imports typechecks cleanly when types are compatible
fn typecheck_should_produce_no_errors_for_valid_imports() {
  let input = "with_imports.td";
  let expected_output = r#"(no diagnostics)"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* import type mismatch */

#[test]
// imported field with wrong type emits field-typ-mismatch
fn typecheck_should_flag_type_mismatch_in_imports() {
  let input = "with_imports_wrong_type.td";
  let expected_output = r#"[field-typ-mismatch] Field 'a' type mismatch: expected number"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
