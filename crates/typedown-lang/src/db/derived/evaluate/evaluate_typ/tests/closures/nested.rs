use super::super::utils::render_construct_from_node;

/* nested closures */

// a nested closure captures the outer param via the RuntimeScope parent chain
#[test]
fn nested_closure_should_capture_outer_param() {
  // Peak stack usage is only 36KB on Linux (valgrind massif)
  // Not sure why this overflows on Windows which defaults to 1MB stack
  // Spawn with explicit 4MB stack to avoid overflow
  let output = render_construct_from_node(
    r#"---
result: ((x) -> (y) -> x + y)(10)(20)
---"#,
    "result",
  );
  assert_eq!(
    output,
    r#"value: 30
diagnostics: []"#
  );
}
