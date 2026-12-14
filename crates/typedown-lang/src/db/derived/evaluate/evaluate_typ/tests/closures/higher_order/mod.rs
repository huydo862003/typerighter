use crate::tests::utils::evaluate::render_inline_resource;

/* closure as first-class value / higher-order */

// a higher-order closure that accepts another closure applies it to its argument
#[test]
fn closure_call_should_evaluate_higher_order_application() {
  let output = render_inline_resource(
    r#"---
result: ((f, x) -> f(x))((x) -> x + 10, 5)
---"#,
  );
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({}) {
  _content: ""
  result: 15
}
(no diagnostics)"#
  );
}
