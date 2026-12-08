use super::super::utils::infer_result_typ;

/* bound variable scope collision bugs */

// follow("owner") field access chain should resolve to string without scope collision
#[test]
fn follow_owner_field_access_should_resolve_to_string() {
  let output = infer_result_typ("typecheck/my_vault", "vault_follow_owner_field.td");
  assert_eq!(
    output,
    r#"type: string
diagnostics: (none)"#
  );
}

// follow_back field access chain should resolve to string without scope collision
#[test]
fn follow_back_owner_field_access_should_resolve_to_string() {
  let output = infer_result_typ("typecheck/my_vault", "vault_follow_back_owner_field.td");
  assert_eq!(
    output,
    r#"type: string
diagnostics: (none)"#
  );
}
