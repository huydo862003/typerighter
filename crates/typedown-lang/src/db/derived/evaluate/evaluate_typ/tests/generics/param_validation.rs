use super::super::utils::render_validate_typ_params_violation;

/* generic type parameter validation */

// passing a type arg that violates its bound emits a TypArgBoundViolation diagnostic
#[test]
fn bounded_typ_param_should_emit_diagnostic_on_violation() {
  let output = render_validate_typ_params_violation();
  assert_eq!(
    output,
    r#"diagnostics:
  typ-arg-bound-violation [0..0]: Type argument 'T0' violates bound 'number': got 'string'"#
  );
}
