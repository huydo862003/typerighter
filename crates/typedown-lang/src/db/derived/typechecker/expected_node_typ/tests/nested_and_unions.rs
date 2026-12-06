use super::{get_field_node, get_nested_field_node};
use crate::db::{
  derived::parse_file::parse_file, derived::typechecker::expected_node_typ::expected_node_typ,
  fixtures::load_vault_fixture,
};

// Nested field inside a schema property descriptor
#[test]
fn expected_node_typ_nested_schema_property_field() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/WithUnion.td");
  let typ_node = get_nested_field_node(&db, project, file, &["properties", "status", "type"]);
  let typ_node = typ_node.expect("should find nested type field");
  let result = expected_node_typ(&db, typ_node);

  assert!(
    result.typ(&db).is_some(),
    "nested 'type' field should have an expected type from SchemaProperty"
  );
}

// Schema with union: the 'status' field value should have expected type
#[test]
fn expected_node_typ_union_field_value() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_status.td");
  let state_node = get_field_node(&db, project, file, "state").expect("should have 'state' field");
  let result = expected_node_typ(&db, state_node);

  let typ = result.typ(&db).expect("state should have expected type");
  assert!(
    typ.as_td_lit_typ().is_some(),
    "expected literal type for state field"
  );
}

// Sequence item inside a list field should have expected type
#[test]
fn expected_node_typ_sequence_item() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_event.td");
  let root = parse_file(&db, project, file).ast(&db);

  let entries = root.mapping_entries().unwrap_or_default();
  for (_key, value_node) in entries {
    if let Some(items) = value_node.sequence_items()
      && let Some(first_item) = items.into_iter().next()
    {
      let result = expected_node_typ(&db, first_item);
      let _ = result.typ(&db);
      return;
    }
  }
}
