use super::super::utils::render_property_descriptor;

/* computed property descriptor */

// a schema property with a valid default and no computed field has no diagnostics
#[test]
fn property_descriptor_should_accept_valid_default() {
  let output = render_property_descriptor(
    r#"---
_type: schema
properties:
  age:
    type: number
    default: 42
---"#,
    "age",
  );
  assert_eq!(
    output,
    r#"descriptor: Some(type=number, default=Some(42), computed=false)
diagnostics: []"#
  );
}

// default type validation is handled by the typecheck query, not resolve_property_descriptor
#[test]
fn property_descriptor_should_not_validate_default_type() {
  let output = render_property_descriptor(
    r#"---
_type: schema
properties:
  age:
    type: number
    default: "not a number"
---"#,
    "age",
  );
  assert_eq!(
    output,
    r#"descriptor: Some(type=number, default=Some("not a number"), computed=false)
diagnostics: []"#
  );
}

// computed return type validation happens in typecheck, not resolve_property_descriptor
#[test]
fn property_descriptor_should_not_validate_computed_return_type() {
  let output = render_property_descriptor(
    r#"---
_type: schema
properties:
  fullName:
    type: number
    computed: (r) -> "hello"
---"#,
    "fullName",
  );
  assert_eq!(
    output,
    r#"descriptor: Some(type=number, default=None, computed=true)
diagnostics: []"#
  );
}

// computed param count validation is handled by the typecheck query
#[test]
fn property_descriptor_should_not_validate_computed_param_count() {
  let output = render_property_descriptor(
    r#"---
_type: schema
properties:
  fullName:
    type: string
    computed: (a, b) -> a + b
---"#,
    "fullName",
  );
  assert_eq!(
    output,
    r#"descriptor: Some(type=string, default=None, computed=true)
diagnostics: []"#
  );
}

// specifying both default and computed on the same property emits a FieldTypMismatch diagnostic
#[test]
fn property_descriptor_should_reject_default_and_computed_together() {
  let output = render_property_descriptor(
    r#"---
_type: schema
properties:
  fullName:
    type: string
    default: "Alice"
    computed: (r) -> "hello"
---"#,
    "fullName",
  );
  assert_eq!(
    output,
    r#"descriptor: None
diagnostics:
  field-typ-mismatch [93..108]: Field 'computed' type mismatch: expected property cannot specify both default and computed"#
  );
}
