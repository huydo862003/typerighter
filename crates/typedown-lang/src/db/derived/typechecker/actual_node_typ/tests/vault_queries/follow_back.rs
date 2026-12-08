use super::super::utils::infer_result_typ;

/* follow_back type inference */

// follow_back(WithBareRef, "owner") via first() should return WithBareRef | null
#[test]
fn follow_back_first_should_return_nullable_schema_typ() {
  let output = infer_result_typ("typecheck/my_vault", "vault_follow_back_owner.td");
  assert_eq!(
    output,
    r#"type: WithBareRef | null
diagnostics: (none)"#
  );
}
