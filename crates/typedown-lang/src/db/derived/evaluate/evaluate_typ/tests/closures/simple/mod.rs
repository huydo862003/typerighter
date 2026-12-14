use crate::tests::utils::evaluate::render_inline_resource;

/* simple closure calls */

// a closure with one param adds 1 to its argument
#[test]
fn closure_call_should_evaluate_simple_arithmetic() {
  let output = render_inline_resource(
    r#"---
result: ((x) -> x + 1)(3)
---"#,
  );
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: number }) {
  _content: ""
  result: 4
}
(no diagnostics)"#
  );
}

// a closure with two params adds them together
#[test]
fn closure_call_should_evaluate_two_param_addition() {
  let output = render_inline_resource(
    r#"---
result: ((x, y) -> x + y)(10, 20)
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

// an identity closure returns its string argument unchanged
#[test]
fn closure_call_should_return_identity_for_string_argument() {
  let output = render_inline_resource(
    r#"---
result: ((x) -> x)("hello")
---"#,
  );
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: "hello" }) {
  _content: ""
  result: "hello"
}
(no diagnostics)"#
  );
}

// a closure stored in a field without being called is a TdFuncObj
#[test]
fn closure_stored_as_field_should_be_func_obj() {
  let output = render_inline_resource(
    r#"---
f: (x) -> x + 1
---"#,
  );
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ f: fn(T0) -> number }) {
  _content: ""
  f: func(fn(T0) -> number)
}
[operand-typ-mismatch] Operand type mismatch for '+': expected number
[field-typ-mismatch] Field 'f' type mismatch: expected fn(T0) -> number"#
  );
}

// a closure with boolean AND evaluates to false when one argument is false
#[test]
fn closure_call_should_evaluate_boolean_and() {
  let output = render_inline_resource(
    r#"---
result: ((x, y) -> x && y)(true, false)
---"#,
  );
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: boolean }) {
  _content: ""
  result: false
}
(no diagnostics)"#
  );
}

// a closure comparing a number to a constant returns the correct boolean
#[test]
fn closure_call_should_evaluate_comparison_expression() {
  let output = render_inline_resource(
    r#"---
result: ((x) -> x > 5)(10)
---"#,
  );
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ result: boolean }) {
  _content: ""
  result: true
}
(no diagnostics)"#
  );
}
