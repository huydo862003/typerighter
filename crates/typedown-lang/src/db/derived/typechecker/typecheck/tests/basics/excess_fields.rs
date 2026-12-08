use crate::tests::utils::typecheck::{typecheck_file, typecheck_file_spans};

/* excess field detection */

#[test]
// field not declared on schema emits unknown-field
fn typecheck_should_flag_excess_field_as_unknown() {
  let input = "excess_field.td";
  let expected_output = r#"[unresolved-schema] Cannot resolve type ' Alice'
[unknown-field] Unknown field 'favorite_color' on type 'Person'"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* diagnostic span */

#[test]
// unknown-field diagnostic range covers the key name, not the value
fn typecheck_should_highlight_key_not_value_for_excess_field() {
  let input = "excess_field.td";
  let expected_output = r#"[unresolved-schema] 24..29 "Alice": Cannot resolve type ' Alice'
[unknown-field] 38..52 "favorite_color": Unknown field 'favorite_color' on type 'Person'"#;
  let output = typecheck_file_spans("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}
