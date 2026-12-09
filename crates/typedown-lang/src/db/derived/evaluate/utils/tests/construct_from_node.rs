use super::utils::render_non_constructible_and_literal;

/* construct_from_node */

// sum and never types have no runtime type while string literal nodes evaluate cleanly
#[test]
fn construct_from_node_should_evaluate_string_literal_without_diagnostics() {
  let output = render_non_constructible_and_literal("\"hello\"\n");
  assert_eq!(
    output,
    r#"sum_runtime: None
never_runtime: None
obj: Some(product({}) {})
diagnostics: []"#
  );
}
