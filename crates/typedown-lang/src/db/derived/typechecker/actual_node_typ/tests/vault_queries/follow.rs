use super::super::utils::infer_result_typ;

/* follow type inference */

// follow("owner") on WithBareRef should return Person | null via first()
#[test]
fn follow_owner_first_should_return_nullable_schema_typ() {
  let output = infer_result_typ("typecheck/my_vault", "vault_follow_owner.td");
  assert_eq!(
    output,
    r#"type: Person | null
diagnostics: (none)"#
  );
}
