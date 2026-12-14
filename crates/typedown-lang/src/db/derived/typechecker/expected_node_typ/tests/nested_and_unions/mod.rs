use crate::db::derived::typechecker::expected_node_typ::expected_node_typ;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;
use crate::tests::utils::typecheck::{
  expect_field_typ, get_nested_field_node, get_sequence_item_node,
};

fn expect_nested_field_typ(caller_file: &str, subdir: &str, file: &str, fields: &[&str]) -> String {
  let (db, project, td_file) = load_local_vault(caller_file, subdir, file);
  let field_node = get_nested_field_node(&db, project, td_file, fields)
    .unwrap_or_else(|| panic!("{file} should have nested field path {fields:?}"));
  let result = expected_node_typ(&db, field_node).get();
  format_typ_result(&db, &result)
}

fn expect_sequence_item_typ(
  caller_file: &str,
  subdir: &str,
  file: &str,
  field: &str,
  index: usize,
) -> String {
  let (db, project, td_file) = load_local_vault(caller_file, subdir, file);
  let item_node = get_sequence_item_node(&db, project, td_file, field, index)
    .unwrap_or_else(|| panic!("{file} should have sequence item {field}[{index}]"));
  let result = expected_node_typ(&db, item_node).get();
  format_typ_result(&db, &result)
}

/* nested schema property descriptors */

// Nested 'type' field inside a schema property descriptor has an expected type
#[test]
fn nested_schema_property_field_should_have_expected_typ() {
  let output = expect_nested_field_typ(
    file!(),
    "fixture",
    "_types/WithUnion.td",
    &["properties", "status", "type"],
  );
  assert_eq!(
    output,
    r#"type: type
diagnostics: (none)"#
  );
}

/* union field values */

// Union field value resolves to a literal type
#[test]
fn union_field_value_should_resolve_to_literal_typ() {
  let output = expect_field_typ(file!(), "fixture", "valid_status.td", "state");
  assert_eq!(
    output,
    r#"type: "draft"
diagnostics: (none)"#
  );
}

/* sequence items */

// First sequence item in a list field has a resolvable expected type
#[test]
fn sequence_item_should_have_resolvable_expected_typ() {
  let output = expect_sequence_item_typ(file!(), "fixture", "valid_pipe_union.td", "tags", 0);
  assert_eq!(
    output,
    r#"type: "backend" | "devops" | "frontend"
diagnostics: (none)"#
  );
}
