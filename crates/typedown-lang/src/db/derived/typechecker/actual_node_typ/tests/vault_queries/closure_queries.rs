use super::super::utils::infer_result_typ;

/* closure inference with vault queries */

// Closure wrapping from_node should not violate bound variables and should warn on nullable field access
#[test]
fn closure_from_node_should_not_have_bound_violation() {
  let output = infer_result_typ("typecheck/my_vault", "vault_closure_from_node.td");
  assert_eq!(
    output,
    r#"type: <none>
diagnostics:
  - [unknown-field] Unknown field 'name' on type 'null | T0 <: metatype_instance<schema>'"#
  );
}

// Closure wrapping from_nodes should not violate bounds and should produce UnknownField on the result
#[test]
fn closure_from_nodes_should_have_unresolved_field_diagnostic() {
  let output = infer_result_typ("typecheck/my_vault", "vault_closure_from_nodes.td");
  assert_eq!(
    output,
    r#"type: <none>
diagnostics:
  - [unknown-field] Unknown field 'name' on type 'Person | null'"#
  );
}
