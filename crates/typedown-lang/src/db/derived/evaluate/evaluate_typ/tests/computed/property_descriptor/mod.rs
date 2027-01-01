use crate::db::derived::evaluate::evaluate_typ::resolve_property_descriptor;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::{make_db, make_root_node};
use crate::tests::utils::obj::render_obj;
use typedown_types::HashSet;

fn render_property_descriptor(content: &str, property_name: &str) -> String {
  let mut db = make_db();
  let root = make_root_node(&mut db, content);
  let mut diagnostics = vec![];
  let entries = root.mapping_entries().expect("should have entries");
  let (_, props_node) = entries.iter().find(|(key, _)| key == "properties").unwrap();
  let props_entries = props_node.mapping_entries().expect("should have entries");
  let (_, prop_node) = props_entries
    .iter()
    .find(|(key, _)| key == property_name)
    .unwrap();
  let descriptor = resolve_property_descriptor(&db, prop_node.clone(), &mut diagnostics);
  let descriptor_str = match descriptor {
    Some(descriptor) => {
      let typ_name = descriptor
        .field_typ
        .resolve(&db)
        .map(|typ| typ.display_name(&db))
        .unwrap_or_else(|| "<unresolved>".to_string());
      let default_str = match descriptor.default_value {
        Some(obj) => format!(
          "Some({})",
          render_obj(&db, &obj, &mut HashSet::default(), false)
        ),
        None => "None".to_string(),
      };
      format!(
        "Some(type={typ_name}, default={default_str}, computed={})",
        descriptor.computed_func.is_some()
      )
    }
    None => "None".to_string(),
  };
  format!(
    "descriptor: {descriptor_str}\n{}",
    format_diagnostics(&diagnostics, None)
  )
}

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
(no diagnostics)"#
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
(no diagnostics)"#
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
(no diagnostics)"#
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
(no diagnostics)"#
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
[field-typ-mismatch] Field 'computed' type mismatch: expected property cannot specify both default and computed"#
  );
}
