use super::helpers::get_result_typ;
use crate::db::fixtures::load_vault_fixture;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::syntax::diagnostic::*;

#[test]
fn vault_from_nodes_valid_schema_returns_node_set() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_from_nodes_valid.td");
  let result = get_result_typ(&db, project, file);
  let typ = result
    .typ(&db)
    .expect("from_nodes(Person) should have a return type");
  assert!(
    typ
      .as_td_schema_typ()
      .is_some_and(|schema| schema.name(&db).starts_with("node_set")),
    "from_nodes(Person) should return node_set, got {}",
    typ.display_name(&db)
  );
  assert!(
    result.diagnostics(&db).is_empty(),
    "from_nodes(Person) should have no diagnostics: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn vault_from_nodes_wrong_type_has_diagnostic() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "vault_from_nodes_wrong_type.td");
  let result = get_result_typ(&db, project, file);
  assert!(
    !result.diagnostics(&db).is_empty(),
    "vault.from_nodes(\"hello\") should have diagnostics"
  );
}

#[test]
fn vault_from_nodes_to_list_returns_parameterized_list() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_from_nodes_to_list.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).expect("should have a type");
  let list = typ.as_td_list_typ().unwrap_or_else(|| {
    panic!(
      "to_list() should return list, got {}",
      typ.display_name(&db)
    )
  });
  let element = list
    .element(&db)
    .expect("to_list() should return parameterized list")
    .resolve(&db)
    .expect("element type should resolve");
  // Element type should be metatype_instance<lit<Person>> which is equivalent to Person
  // Not obj (which would mean unparameterized)
  assert!(
    !element.as_td_obj_typ().is_some(),
    "to_list() element should not be obj (should be parameterized), got {}",
    element.display_name(&db)
  );
}

#[test]
fn vault_from_nodes_count_returns_number() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_from_nodes_count.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).expect("should have a type");
  assert!(
    typ.as_td_number_typ().is_some(),
    "vault.from_nodes(Person).count() should return number, got {}",
    typ.display_name(&db)
  );
}

#[test]
fn vault_from_nodes_first_returns_person_or_null() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_from_nodes_first.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).expect("should have a type");
  let sum = typ.as_td_sum_typ().unwrap_or_else(|| {
    panic!(
      "first() should return nullable, got {}",
      typ.display_name(&db)
    )
  });
  // Sum should contain a non-obj type (Person via metatype_instance) and null
  let members: Vec<_> = sum
    .members(&db)
    .iter()
    .filter_map(|member| member.resolve(&db))
    .collect();
  assert!(
    members
      .iter()
      .any(|member| member.as_td_null_typ().is_some()),
    "first() should include null, got {}",
    typ.display_name(&db)
  );
  assert!(
    members
      .iter()
      .any(|member| !member.as_td_null_typ().is_some() && !member.as_td_obj_typ().is_some()),
    "first() should include a parameterized element (not obj), got {}",
    typ.display_name(&db)
  );
}

#[test]
fn vault_from_nodes_filter_returns_node_set() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_from_nodes_filter.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).expect("should have a type");
  assert!(
    typ
      .as_td_schema_typ()
      .is_some_and(|schema| schema.name(&db).starts_with("node_set")),
    "vault.from_nodes(Person).filter(...) should return node_set, got {}",
    typ.display_name(&db)
  );
}

#[test]
fn vault_from_nodes_chain_filter_count_returns_number() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_from_nodes_chain.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).expect("should have a type");
  assert!(
    typ.as_td_number_typ().is_some(),
    "vault.from_nodes(Person).filter(...).count() should return number, got {}",
    typ.display_name(&db)
  );
}

#[test]
fn vault_from_nodes_follow_returns_node_set() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_from_nodes_follow.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).expect("should have a type");
  assert!(
    typ
      .as_td_schema_typ()
      .is_some_and(|schema| schema.name(&db).starts_with("node_set")),
    "follow() should return node_set, got {}",
    typ.display_name(&db)
  );
}

#[test]
fn vault_from_nodes_filter_first_preserves_parameterization() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "vault_from_nodes_filter_first.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).expect("should have a type");
  let sum = typ.as_td_sum_typ().unwrap_or_else(|| {
    panic!(
      "filter(...).first() should return nullable, got {}",
      typ.display_name(&db)
    )
  });
  let members: Vec<_> = sum
    .members(&db)
    .iter()
    .filter_map(|member| member.resolve(&db))
    .collect();
  assert!(
    members
      .iter()
      .any(|member| member.as_td_null_typ().is_some()),
    "filter(...).first() should include null, got {}",
    typ.display_name(&db)
  );
  assert!(
    members
      .iter()
      .any(|member| !member.as_td_null_typ().is_some() && !member.as_td_obj_typ().is_some()),
    "filter(...).first() should include parameterized element (not obj), got {}",
    typ.display_name(&db)
  );
}

#[test]
fn vault_from_nodes_filter_to_list_preserves_parameterization() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "vault_from_nodes_filter_to_list.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).expect("should have a type");
  let list = typ.as_td_list_typ().unwrap_or_else(|| {
    panic!(
      "filter(...).to_list() should return list, got {}",
      typ.display_name(&db)
    )
  });
  assert!(
    list.element(&db).is_some(),
    "filter(...).to_list() should return parameterized list, got {}",
    typ.display_name(&db)
  );
}

#[test]
fn vault_from_nodes_first_field_access_on_nullable_has_diagnostic() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "vault_from_nodes_first_field.td");
  let result = get_result_typ(&db, project, file);
  // first() returns Person | null, accessing .name on nullable produces UnknownField
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      &diagnostic.kind,
      TdDiagnosticKind::UnknownField { field, on_typ }
        if field == "name" && on_typ.contains("Person") && on_typ.contains("null")
    )),
    "first().name on nullable should produce UnknownField with Person | null, got {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn vault_from_nodes_to_list_index_field_access() {
  let (db, project, file) = load_vault_fixture(
    "typecheck/my_vault",
    "vault_from_nodes_to_list_index_field.td",
  );
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).unwrap_or_else(|| {
    panic!(
      "to_list()[0].name should resolve. diagnostics: {:?}",
      result.diagnostics(&db)
    )
  });
  // to_list()[0].name should be string
  assert!(
    typ.as_td_string_typ().is_some(),
    "to_list()[0].name should be string, got {}",
    typ.display_name(&db)
  );
}

#[test]
fn vault_from_nodes_builtin_type_has_diagnostic() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_from_nodes_number.td");
  let result = get_result_typ(&db, project, file);
  assert!(
    !result.diagnostics(&db).is_empty(),
    "vault.from_nodes(number) should have diagnostics"
  );
}

/* vault.from_node type inference */

#[test]
fn vault_from_node_returns_parameterized_node_set() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_from_node_valid.td");
  let result = get_result_typ(&db, project, file);
  let typ = result
    .typ(&db)
    .expect("from_node(self) should have a return type");
  assert!(
    typ
      .as_td_schema_typ()
      .is_some_and(|schema| schema.name(&db).starts_with("node_set")),
    "from_node(self) should return node_set, got {}",
    typ.display_name(&db)
  );
  assert!(
    result.diagnostics(&db).is_empty(),
    "from_node(self) should have no diagnostics: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn vault_from_node_first_returns_person_or_null() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_from_node_first.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).expect("should have a type");
  let sum = typ.as_td_sum_typ().unwrap_or_else(|| {
    panic!(
      "from_node(self).first() should return nullable, got {}",
      typ.display_name(&db)
    )
  });
  let members: Vec<_> = sum
    .members(&db)
    .iter()
    .filter_map(|member| member.resolve(&db))
    .collect();
  assert!(
    members
      .iter()
      .any(|member| member.as_td_null_typ().is_some()),
    "from_node(self).first() should include null, got {}",
    typ.display_name(&db)
  );
  assert!(
    members
      .iter()
      .any(|member| !member.as_td_null_typ().is_some() && !member.as_td_obj_typ().is_some()),
    "from_node(self).first() should include Person (not obj), got {}",
    typ.display_name(&db)
  );
}

#[test]
fn vault_from_node_to_list_index_field_access() {
  let (db, project, file) = load_vault_fixture(
    "typecheck/my_vault",
    "vault_from_node_to_list_index_field.td",
  );
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).unwrap_or_else(|| {
    panic!(
      "from_node(self).to_list()[0].name should resolve. diagnostics: {:?}",
      result.diagnostics(&db)
    )
  });
  assert!(
    typ.as_td_string_typ().is_some(),
    "from_node(self).to_list()[0].name should be string, got {}",
    typ.display_name(&db)
  );
}

// Closure inference with vault queries

#[test]
fn check_closure_from_node_infers_field_type() {
  // ((x) -> vault.from_node(x))(self).first().name
  // x inferred as metatype_instance<schema_meta> from from_node's param bound
  // first() returns Person | null, .name on nullable produces UnknownField
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_closure_from_node.td");
  let result = get_result_typ(&db, project, file);
  let diagnostics = result.diagnostics(&db);
  // No bound violation (free variable inherits callee's bound)
  assert!(
    !diagnostics.iter().any(|diagnostic| matches!(
      &diagnostic.kind,
      TdDiagnosticKind::TypArgBoundViolation { .. }
    )),
    "should not have bound violation, got {:?}",
    diagnostics
  );
  // .name on nullable Person | null produces UnknownField mentioning both Person and null
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      &diagnostic.kind,
      TdDiagnosticKind::UnknownField { field, on_typ }
        if field == "name" && on_typ.contains("null")
    )),
    "first().name on nullable should warn about null, got {:?}",
    diagnostics
  );
  // .name on nullable returns None (can't resolve field on union with null)
  assert!(
    result.typ(&db).is_none(),
    "field access on nullable should not resolve"
  );
}

#[test]
fn check_closure_from_nodes_has_unresolved_field() {
  // ((x) -> vault.from_nodes(x).first())(Person).name
  // Type doesn't fully resolve through closure, metatype_instance stays unresolved
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_closure_from_nodes.td");
  let result = get_result_typ(&db, project, file);
  let diagnostics = result.diagnostics(&db);
  // No bound violation
  assert!(
    !diagnostics.iter().any(|diagnostic| matches!(
      &diagnostic.kind,
      TdDiagnosticKind::TypArgBoundViolation { .. }
    )),
    "should not have bound violation, got {:?}",
    diagnostics
  );
  // .name on unresolved metatype_instance produces UnknownField
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(&diagnostic.kind, TdDiagnosticKind::UnknownField { .. })),
    "expected unresolved field from closure inference, got {:?}",
    result.diagnostics(&db)
  );
}

/* follow type inference */

#[test]
fn vault_follow_owner_first_returns_person_or_null() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_follow_owner.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).unwrap_or_else(|| {
    panic!(
      "follow(\"owner\").first() should typecheck. diagnostics: {:?}",
      result.diagnostics(&db)
    )
  });
  let sum = typ.as_td_sum_typ().unwrap_or_else(|| {
    panic!(
      "follow(\"owner\").first() should return nullable, got {}",
      typ.display_name(&db)
    )
  });
  let members: Vec<_> = sum
    .members(&db)
    .iter()
    .filter_map(|member| member.resolve(&db))
    .collect();
  assert!(
    members
      .iter()
      .any(|member| member.as_td_null_typ().is_some()),
    "should include null, got {}",
    typ.display_name(&db)
  );
  // Blocked: BoundVariable(0) scope collision causes Unwrap<Projection<...>> to not resolve
  // When fixed, follow("owner") on WithBareRef should return Person via Unwrap<Person | null>
  assert!(
    members.iter().any(|member| member
      .as_td_schema_typ()
      .is_some_and(|schema| schema.name(&db) == "Person")),
    "should include Person, got {}",
    typ.display_name(&db)
  );
}

/* follow_back type inference */

#[test]
fn vault_follow_back_first_returns_with_bare_ref_or_null() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_follow_back_owner.td");
  let result = get_result_typ(&db, project, file);
  let typ = result.typ(&db).unwrap_or_else(|| {
    panic!(
      "follow_back().first() should typecheck. diagnostics: {:?}",
      result.diagnostics(&db)
    )
  });
  let sum = typ.as_td_sum_typ().unwrap_or_else(|| {
    panic!(
      "follow_back().first() should return nullable, got {}",
      typ.display_name(&db)
    )
  });
  let members: Vec<_> = sum
    .members(&db)
    .iter()
    .filter_map(|member| member.resolve(&db))
    .collect();
  assert!(
    members
      .iter()
      .any(|member| member.as_td_null_typ().is_some()),
    "should include null, got {}",
    typ.display_name(&db)
  );
  // Blocked: metatype_instance<schema> doesn't resolve to WithBareRef
  // When fixed, follow_back(WithBareRef, "owner") should return WithBareRef
  assert!(
    members.iter().any(|member| member
      .as_td_schema_typ()
      .is_some_and(|schema| schema.name(&db) == "WithBareRef")),
    "should include WithBareRef, got {}",
    typ.display_name(&db)
  );
}

/* Bound variable scope collision bugs */

#[test]
fn vault_follow_owner_field_access_resolves() {
  // follow("owner") on WithBareRef gives node_set<Person>
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "vault_follow_owner_field.td");
  let result = get_result_typ(&db, project, file);
  let typ = result
    .typ(&db)
    .unwrap_or_else(|| panic!("should resolve. diagnostics: {:?}", result.diagnostics(&db)));
  assert!(
    typ.as_td_string_typ().is_some(),
    "should be string, got {}",
    typ.display_name(&db)
  );
}

#[test]
fn vault_follow_back_owner_field_access_resolves() {
  // follow_back(WithBareRef, "owner") gives node_set<WithBareRef>
  // to_list()[0].name resolves to string
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "vault_follow_back_owner_field.td");
  let result = get_result_typ(&db, project, file);
  let typ = result
    .typ(&db)
    .unwrap_or_else(|| panic!("should resolve. diagnostics: {:?}", result.diagnostics(&db)));
  assert!(
    typ.as_td_string_typ().is_some(),
    "should be string, got {}",
    typ.display_name(&db)
  );
}
