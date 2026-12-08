use super::utils::{expect_field_typ, expect_nested_field_typ, expect_sequence_item_typ};

/* nested schema property descriptors */

// Nested 'type' field inside a schema property descriptor has an expected type
#[test]
fn nested_schema_property_field_should_have_expected_typ() {
  let output = expect_nested_field_typ(
    "typecheck/my_vault",
    "_types/WithUnion.td",
    &["properties", "status", "type"],
  );
  assert_eq!(
    output,
    r#"type: type
diagnostics: (none)"#
  );
}

/* union field values */

// Union field value resolves to a literal type
#[test]
fn union_field_value_should_resolve_to_literal_typ() {
  let output = expect_field_typ("typecheck/my_vault", "valid_status.td", "state");
  assert_eq!(
    output,
    r#"type: "draft"
diagnostics: (none)"#
  );
}

/* sequence items */

// First sequence item in a list field has a resolvable expected type
#[test]
fn sequence_item_should_have_resolvable_expected_typ() {
  let output = expect_sequence_item_typ("typecheck/my_vault", "valid_pipe_union.td", "tags", 0);
  assert_eq!(
    output,
    r#"type: "backend" | "devops" | "frontend"
diagnostics: (none)"#
  );
}
