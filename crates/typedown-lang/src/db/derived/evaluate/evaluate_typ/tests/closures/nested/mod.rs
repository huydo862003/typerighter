use crate::tests::utils::evaluate::render_inline_resource;

/* nested closures */

// a nested closure captures the outer param via the RuntimeScope parent chain
#[test]
fn nested_closure_should_capture_outer_param() {
  // Peak stack usage is only 36KB on Linux (valgrind massif)
  // Not sure why this overflows on Windows which defaults to 1MB stack
  // Spawn with explicit 4MB stack to avoid overflow
  let output = render_inline_resource(
    r#"---
result: ((x) -> (y) -> x + y)(10)(20)
---"#,
  );
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: number }) {
  _content: ""
  result: 30
}
(no diagnostics)"#
  );
}
