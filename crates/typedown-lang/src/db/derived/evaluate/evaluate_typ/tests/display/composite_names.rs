use super::super::utils::{
  render_instantiated_dict_display_name, render_instantiated_list_display_name,
  render_product_display_name, render_sum_display_name,
};

/* composite type display names */

// a sum type displays members joined by ' | '
#[test]
fn sum_typ_should_display_members_pipe_separated() {
  let output = render_sum_display_name();
  assert_eq!(output, r#"string | number"#);
}

// a product type displays as a brace-wrapped field list
#[test]
fn product_typ_should_display_as_brace_wrapped_fields() {
  let output = render_product_display_name(None);
  assert_eq!(output, r#"{ name: string }"#);
}

// an instantiated list displays with the type argument in brackets
#[test]
fn instantiated_list_typ_should_display_with_type_arg() {
  let output = render_instantiated_list_display_name();
  assert_eq!(output, r#"list[string]"#);
}

// an instantiated dict displays both key and value type args in brackets
#[test]
fn instantiated_dict_typ_should_display_with_key_and_value_args() {
  let output = render_instantiated_dict_display_name();
  assert_eq!(output, r#"dict[string, number]"#);
}

// an anonymous product with no name displays as a brace-wrapped field list
#[test]
fn anonymous_product_typ_should_display_as_brace_wrapped_fields() {
  let output = render_product_display_name(None);
  assert_eq!(output, r#"{ name: string }"#);
}
