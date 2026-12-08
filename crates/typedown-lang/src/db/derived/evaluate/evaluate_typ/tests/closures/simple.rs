use super::super::utils::render_construct_from_node;

/* simple closure calls */

// a closure with one param adds 1 to its argument
#[test]
fn closure_call_should_evaluate_simple_arithmetic() {
  let output = render_construct_from_node(
    r#"---
result: ((x) -> x + 1)(3)
---"#,
    "result",
  );
  assert_eq!(
    output,
    r#"value: 4
diagnostics: []"#
  );
}

// a closure with two params adds them together
#[test]
fn closure_call_should_evaluate_two_param_addition() {
  let output = render_construct_from_node(
    r#"---
result: ((x, y) -> x + y)(10, 20)
---"#,
    "result",
  );
  assert_eq!(
    output,
    r#"value: 30
diagnostics: []"#
  );
}

// an identity closure returns its string argument unchanged
#[test]
fn closure_call_should_return_identity_for_string_argument() {
  let output = render_construct_from_node(
    r#"---
result: ((x) -> x)("hello")
---"#,
    "result",
  );
  assert_eq!(
    output,
    r#"value: "hello"
diagnostics: []"#
  );
}

// a closure stored in a field without being called is a TdFuncObj
#[test]
fn closure_stored_as_field_should_be_func_obj() {
  let output = render_construct_from_node(
    r#"---
f: (x) -> x + 1
---"#,
    "f",
  );
  assert_eq!(
    output,
    r#"value: func(fn(T0) -> number)
diagnostics: []"#
  );
}

// a closure with boolean AND evaluates to false when one argument is false
#[test]
fn closure_call_should_evaluate_boolean_and() {
  let output = render_construct_from_node(
    r#"---
result: ((x, y) -> x && y)(true, false)
---"#,
    "result",
  );
  assert_eq!(
    output,
    r#"value: false
diagnostics: []"#
  );
}

// a closure comparing a number to a constant returns the correct boolean
#[test]
fn closure_call_should_evaluate_comparison_expression() {
  let output = render_construct_from_node(
    r#"---
result: ((x) -> x > 5)(10)
---"#,
    "result",
  );
  assert_eq!(
    output,
    r#"value: true
diagnostics: []"#
  );
}
