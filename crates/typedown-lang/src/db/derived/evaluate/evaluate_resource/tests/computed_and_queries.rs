use crate::db::types::TdRuntimeObj;
use crate::db::{
  derived::evaluate::evaluate_resource::evaluate_resource,
  derived::name_resolver::file_symbol::file_symbol, fixtures::load_vault_fixture,
};
use crate::integrations::export::export_page_resource_markdown;
use typedown_types::either::Either;

#[test]
fn evaluate_resource_with_computed_field() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "computed_resource.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");
  let result = evaluate_resource(&db, symbol);
  let obj = result.value(&db).expect("should produce an object");
  let full_name = obj
    .get_owned_field(&db, "fullName")
    .expect("should evaluate computed fullName field");
  let string_obj = full_name.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(string_obj.value(&db), "Alice Smith");
}

#[test]
fn evaluate_computed_field_with_field_access() {
  let (db, project, file) =
    load_vault_fixture("evaluate/my_vault", "computed_field_access_resource.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");
  let obj = evaluate_resource(&db, symbol)
    .value(&db)
    .expect("should produce an object");
  let full_name = obj
    .get_owned_field(&db, "fullName")
    .expect("should evaluate computed fullName from field access");
  let string_obj = full_name
    .as_td_string_obj()
    .expect("expected TdStrObj for computed result");
  assert_eq!(string_obj.value(&db), "Alice Smith");
}

#[test]
fn evaluate_computed_field_with_vault_query() {
  let (db, project, file) =
    load_vault_fixture("evaluate/my_vault", "computed_vault_query_resource.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");
  let result = evaluate_resource(&db, symbol);
  let obj = result.value(&db).expect("should produce an object");
  let person_count = obj
    .get_owned_field(&db, "personCount")
    .expect("should evaluate computed personCount from vault query");
  let num_obj = person_count
    .as_td_number_obj()
    .expect("expected TdNumberObj for vault query count result");
  assert!(
    result.diagnostics(&db).is_empty(),
    "computed vault query should produce no diagnostics: {:?}",
    result.diagnostics(&db)
  );
  assert_eq!(num_obj.value(&db), 27.0);
}

#[test]
fn imports_resolve_module_fields() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "with_imports.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");

  let result = evaluate_resource(&db, symbol);
  assert!(
    result.value(&db).is_some(),
    "should produce an object, diagnostics: {:?}",
    result.diagnostics(&db)
  );
  let obj = result.value(&db).unwrap();
  let brand = obj
    .get_owned_field(&db, "brand")
    .expect("should have brand field");
  let brand_string = brand.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(brand_string.value(&db), "#4F6BCA");
}

#[test]
fn imports_stripped_from_export() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "with_imports.td");
  let result = export_page_resource_markdown(&db, project, file);
  let exported = result.expect("file with imports should export");
  let header = exported.header;
  // Header uses bindings _type format: fields are nested under "fields"
  let fields = header
    .get("fields")
    .and_then(|val| val.as_object())
    .expect("header should have fields object");
  assert!(
    !fields.contains_key("_imports"),
    "_imports should be stripped from export"
  );
  assert_eq!(
    fields.get("brand").and_then(|value| value.as_str()),
    Some("#4F6BCA"),
    "brand should resolve to imported color value"
  );
}

// vault.from_nodes(Person).to_list() produces a list of Person objects
#[test]
fn vault_query_to_list_produces_person_list() {
  let (db, project, file) =
    load_vault_fixture("evaluate/graph_query_vault", "vault_query_to_list.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a symbol");
  let obj = evaluate_resource(&db, symbol)
    .value(&db)
    .expect("should produce an object");
  let result = obj
    .get_owned_field(&db, "result")
    .expect("should have result field");
  let list = result.as_td_list_obj().expect("result should be a list");
  let items = list.items(&db);
  // 3 Person files: alice, bob, carol
  assert_eq!(
    items.len(),
    3,
    "to_list should return exactly 3 Person objects, got {}",
    items.len()
  );
  // Collect names from all items
  let names: Vec<String> = items
    .iter()
    .filter_map(|item| match item {
      Either::Right(obj) => obj.get_owned_field(&db, "name").and_then(|name| {
        name
          .as_td_string_obj()
          .map(|schema_name| schema_name.value(&db))
      }),
      Either::Left(_) => None,
    })
    .collect();
  assert!(
    names.contains(&"Alice".to_string()),
    "should contain Alice, got {:?}",
    names
  );
  assert!(
    names.contains(&"Bob".to_string()),
    "should contain Bob, got {:?}",
    names
  );
  assert!(
    names.contains(&"Carol".to_string()),
    "should contain Carol, got {:?}",
    names
  );
}

// vault.from_nodes(Person).first() produces a Person (not null)
#[test]
fn vault_query_first_produces_person() {
  let (db, project, file) =
    load_vault_fixture("evaluate/graph_query_vault", "vault_query_first.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a symbol");
  let obj = evaluate_resource(&db, symbol)
    .value(&db)
    .expect("should produce an object");
  let result = obj
    .get_owned_field(&db, "result")
    .expect("should have result field");
  assert!(
    !result.is_td_null_obj(),
    "first() on non-empty set should not be null"
  );
  // Should have name and age fields (Person schema)
  let name = result
    .get_owned_field(&db, "name")
    .expect("first() should return a Person with a name field");
  assert!(name.as_td_string_obj().is_some(), "name should be a string");
  let age = result
    .get_owned_field(&db, "age")
    .expect("first() should return a Person with an age field");
  assert!(age.as_td_number_obj().is_some(), "age should be a number");
}

// vault.from_nodes(Person).count() produces a number
#[test]
fn vault_query_count_produces_number() {
  let (db, project, file) =
    load_vault_fixture("evaluate/graph_query_vault", "vault_query_count.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a symbol");
  let obj = evaluate_resource(&db, symbol)
    .value(&db)
    .expect("should produce an object");
  let result = obj
    .get_owned_field(&db, "result")
    .expect("should have result field");
  let number = result
    .as_td_number_obj()
    .expect("count() should produce a number");
  assert_eq!(
    number.value(&db) as u64,
    3,
    "count() should be exactly 3 (alice, bob, carol), got {}",
    number.value(&db)
  );
}
