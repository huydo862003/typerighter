use super::super::utils::infer_result_typ;

/* vault.from_nodes type inference */

// vault.from_nodes(Person) with a valid schema type should return a node_set
#[test]
fn from_nodes_valid_schema_should_return_node_set() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_valid.td");
  assert_eq!(
    output,
    r#"type: node_set<Person>
diagnostics: (none)"#
  );
}

// vault.from_nodes with a non-schema argument should produce a diagnostic
#[test]
fn from_nodes_wrong_arg_type_should_have_diagnostic() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_wrong_type.td");
  assert_eq!(
    output,
    r#"type: node_set<metatype_instance<schema>>
diagnostics:
  - [typ-arg-bound-violation] Type argument 'T0' violates bound 'schema': got '"hello"'"#
  );
}

// vault.from_nodes(Person).to_list() should return a parameterized list, not list[obj]
#[test]
fn from_nodes_to_list_should_return_parameterized_list() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_to_list.td");
  assert_eq!(
    output,
    r#"type: list[Person]
diagnostics: (none)"#
  );
}

// vault.from_nodes(Person).count() should return number
#[test]
fn from_nodes_count_should_return_number() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_count.td");
  assert_eq!(
    output,
    r#"type: number
diagnostics: (none)"#
  );
}

// vault.from_nodes(Person).first() should return Person | null (nullable)
#[test]
fn from_nodes_first_should_return_nullable_schema_typ() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_first.td");
  assert_eq!(
    output,
    r#"type: Person | null
diagnostics: (none)"#
  );
}

// vault.from_nodes(Person).filter(...) should return a node_set
#[test]
fn from_nodes_filter_should_return_node_set() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_filter.td");
  assert_eq!(
    output,
    r#"type: node_set<Person>
diagnostics: (none)"#
  );
}

// vault.from_nodes(Person).filter(...).count() should return number
#[test]
fn from_nodes_chain_filter_count_should_return_number() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_chain.td");
  assert_eq!(
    output,
    r#"type: number
diagnostics: (none)"#
  );
}

// vault.from_nodes(Person).follow(...) should return a node_set
#[test]
fn from_nodes_follow_should_return_node_set() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_follow.td");
  assert_eq!(
    output,
    r#"type: node_set<string>
diagnostics: (none)"#
  );
}

// vault.from_nodes(Person).filter(...).first() should preserve the parameterized element type
#[test]
fn from_nodes_filter_first_should_preserve_parameterization() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_filter_first.td");
  assert_eq!(
    output,
    r#"type: Person | null
diagnostics: (none)"#
  );
}

// vault.from_nodes(Person).filter(...).to_list() should return a parameterized list
#[test]
fn from_nodes_filter_to_list_should_preserve_parameterization() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_filter_to_list.td");
  assert_eq!(
    output,
    r#"type: list[Person]
diagnostics: (none)"#
  );
}

// Accessing a field on first() result (Person | null) should produce an UnknownField diagnostic
#[test]
fn from_nodes_first_field_access_on_nullable_should_have_diagnostic() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_first_field.td");
  assert_eq!(
    output,
    r#"type: <none>
diagnostics:
  - [unknown-field] Unknown field 'name' on type 'Person | null'"#
  );
}

// to_list()[0].name on a node_set<Person> should return string
#[test]
fn from_nodes_to_list_index_field_access_should_return_string() {
  let output = infer_result_typ(
    "typecheck/my_vault",
    "vault_from_nodes_to_list_index_field.td",
  );
  assert_eq!(
    output,
    r#"type: string
diagnostics: (none)"#
  );
}

// vault.from_nodes(number) with a built-in type should produce a diagnostic
#[test]
fn from_nodes_builtin_type_arg_should_have_diagnostic() {
  let output = infer_result_typ("typecheck/my_vault", "vault_from_nodes_number.td");
  assert_eq!(
    output,
    r#"type: node_set<metatype_instance<schema>>
diagnostics:
  - [typ-arg-bound-violation] Type argument 'T0' violates bound 'schema': got 'type'"#
  );
}
