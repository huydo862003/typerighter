use super::utils::{expect_field_typ, expect_root_typ};

/* typed schema fields */

// Known field on a typed schema returns the declared member type
#[test]
fn known_field_should_return_member_typ() {
  let output = expect_field_typ("typecheck/my_vault", "valid_person.td", "name");
  assert_eq!(
    output,
    r#"type: string
diagnostics: (none)"#
  );
}

/* untyped mappings */

// Untyped mapping root has no expected type
#[test]
fn untyped_mapping_should_return_no_typ() {
  let output = expect_root_typ("typecheck/my_vault", "literal_value.td");
  assert_eq!(
    output,
    r#"type: <none>
diagnostics: (none)"#
  );
}

/* schemaless files */

// File with no frontmatter returns a product type
#[test]
fn no_frontmatter_should_return_product_typ() {
  let output = expect_root_typ("typecheck/my_vault", "no_frontmatter.td");
  assert_eq!(
    output,
    r#"type: {}
diagnostics: (none)"#
  );
}
