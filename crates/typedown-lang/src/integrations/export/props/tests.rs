use super::super::*;
use crate::tests::utils::fixture::load_vault_fixture;
use serde_json::json;

/* prop descriptor export */

// List fields export with correct widget and items type
#[test]
fn export_list_field_schema_should_produce_list_widget() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/WithListField.td");
  let props =
    export_prop_descriptors(&db, project, file).expect("WithListField schema should export");
  assert_eq!(props["tags"]["widget"], "list");
  assert_eq!(props["tags"]["items"]["widget"], "text");
  assert_eq!(props["scores"]["widget"], "list");
  assert_eq!(props["scores"]["items"]["widget"], "number");
}

// Primitive schema fields export with correct widget types
#[test]
fn export_schema_props_should_map_primitive_types_to_widgets() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Person.td");
  let props = export_prop_descriptors(&db, project, file).expect("Person schema should export");
  assert_eq!(props["name"]["widget"], "text");
  assert_eq!(props["age"]["widget"], "number");
}

// Sum type with string literals exports as select widget
#[test]
fn export_schema_select_prop_should_produce_select_widget_with_options() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Status.td");
  let props = export_prop_descriptors(&db, project, file).expect("Status schema should export");
  assert_eq!(props["status"]["widget"], "select");
  assert_eq!(
    props["status"]["options"],
    json!(["archived", "draft", "published"])
  );
}

// Schema relation field exports with schema reference
#[test]
fn export_schema_relation_prop_should_include_schema_name() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Event.td");
  let props = export_prop_descriptors(&db, project, file).expect("Event schema should export");
  assert_eq!(props["title"]["widget"], "text");
  assert_eq!(props["location"]["widget"], "relation");
  assert_eq!(props["location"]["schema"], "Address");
}

// List relation field exports as list of relation widgets
#[test]
fn export_schema_list_relation_prop_should_nest_relation_inside_list() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/BookType.td");
  let props = export_prop_descriptors(&db, project, file).expect("BookType schema should export");
  assert_eq!(
    props["parent"]["widget"], "relation",
    "parent should be relation widget"
  );
  assert_eq!(props["parent"]["schema"], "Person");
  assert_eq!(
    props["concepts"]["widget"], "list",
    "concepts should be list widget"
  );
  assert_eq!(
    props["concepts"]["items"]["widget"], "relation",
    "concepts items should be relation widget"
  );
  assert_eq!(props["concepts"]["items"]["schema"], "Person");
}

// Resource files (non-schema) return None from export_prop_descriptors
#[test]
fn export_returns_none_for_non_schema_should_be_none() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let result = export_prop_descriptors(&db, project, file);
  assert!(
    result.is_none(),
    "resource file should return None from export_prop_descriptors"
  );
}
