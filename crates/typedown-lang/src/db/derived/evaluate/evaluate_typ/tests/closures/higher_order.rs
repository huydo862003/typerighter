use super::super::utils::render_construct_from_node;

/* closure as first-class value / higher-order */

// a higher-order closure that accepts another closure applies it to its argument
#[test]
fn closure_call_should_evaluate_higher_order_application() {
  let output = render_construct_from_node(
    r#"---
result: ((f, x) -> f(x))((x) -> x + 10, 5)
---"#,
    "result",
  );
  assert_eq!(
    output,
    r#"value: 15
diagnostics: []"#
  );
}
