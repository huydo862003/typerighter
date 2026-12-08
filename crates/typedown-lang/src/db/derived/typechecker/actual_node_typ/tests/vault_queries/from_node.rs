use super::super::utils::infer_result_typ;

/* vault.from_node type inference */

// vault.from_node(self) should return a parameterized node_set
#[test]
fn from_node_valid_should_return_parameterized_node_set() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_node_valid.td");
  assert_eq!(
    output,
    r#"type: node_set<Person>
diagnostics: (none)"#
  );
}

// vault.from_node(self).first() should return Person | null
#[test]
fn from_node_first_should_return_nullable_schema_typ() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_node_first.td");
  assert_eq!(
    output,
    r#"type: Person | null
diagnostics: (none)"#
  );
}

// vault.from_node(self).to_list()[0].name should return string
#[test]
fn from_node_to_list_index_field_access_should_return_string() {
  let output = infer_result_typ(
    "typecheck/my_vault",
    "vault_from_node_to_list_index_field.td",
  );
  assert_eq!(
    output,
    r#"type: string
diagnostics: (none)"#
  );
}
