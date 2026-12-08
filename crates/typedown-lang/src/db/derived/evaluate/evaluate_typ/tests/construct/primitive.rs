use super::super::utils::{
  render_bool_construct, render_construct_from_node, render_number_construct,
  render_string_construct, render_string_construct_with_number,
};

/* primitive construct */

// constructing a string typ with a matching string obj returns the value
#[test]
fn string_typ_should_construct_from_matching_obj() {
  let output = render_string_construct("hello");
  assert_eq!(output, r#"Some("hello")"#);
}

// constructing a number typ with a matching number obj returns the value
#[test]
fn number_typ_should_construct_from_matching_obj() {
  let output = render_number_construct(42.0);
  assert_eq!(output, r#"Some(42)"#);
}

// constructing a bool typ with a matching bool obj returns the value
#[test]
fn bool_typ_should_construct_from_matching_obj() {
  let output = render_bool_construct(true);
  assert_eq!(output, r#"Some(true)"#);
}

// constructing a string typ with a mismatched number obj returns None
#[test]
fn string_typ_should_reject_mismatched_argument_type() {
  let output = render_string_construct_with_number(42.0);
  assert_eq!(output, r#"None"#);
}

// a plain mapping node with no schema annotation falls back to dict construction
#[test]
fn object_node_should_fallback_to_dict_construct() {
  let output = render_construct_from_node(
    r#"---
name: "Alice"
age: 42
---"#,
    "name",
  );
  assert_eq!(
    output,
    r#"value: "Alice"
diagnostics: []"#
  );
}
