use super::super::utils::infer_result_typ;

/* closure type inference */

// Closure with no context infers param type from body usage (binary op requires number)
#[test]
fn closure_should_infer_param_typ_from_body() {
  let output = infer_result_typ("typecheck/my_vault", "closure_infer_from_binary_op.td");
  assert_eq!(
    output,
    r#"type: number
diagnostics: (none)"#
  );
}

// Generic identity closure applied to a string literal instantiates to that literal type
#[test]
fn generic_identity_closure_should_instantiate_to_arg_typ() {
  let output = infer_result_typ("typecheck/my_vault", "closure_identity_generic.td");
  assert_eq!(
    output,
    r#"type: "hello"
diagnostics: (none)"#
  );
}

// Nested closure captures the outer variable's type at the call site
#[test]
fn nested_closure_should_capture_outer_bound_variable() {
  let output = infer_result_typ("typecheck/my_vault", "nested_closure_identity.td");
  assert_eq!(
    output,
    r#"type: 42
diagnostics: (none)"#
  );
}
