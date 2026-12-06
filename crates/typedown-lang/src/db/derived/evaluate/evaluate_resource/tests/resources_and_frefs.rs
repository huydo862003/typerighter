use crate::db::types::TdRuntimeObj;
use crate::db::{
  derived::evaluate::evaluate_resource::evaluate_resource,
  derived::name_resolver::file_symbol::file_symbol, fixtures::load_vault_fixture,
};

// A valid resource with _type produces an object with the declared fields
#[test]
fn evaluate_resource_valid_person() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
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
  let name_obj = obj.get_owned_field(&db, "name").expect("should have name");
  let name_string = name_obj.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(name_string.value(&db), "Alice");
}

// A field value that doesn't match the declared schema type produces diagnostics
#[test]
fn evaluate_resource_wrong_typ_has_diagnostics() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "wrong_field_type.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");

  let result = evaluate_resource(&db, symbol);
  assert!(
    !result.diagnostics(&db).is_empty(),
    "should have diagnostics for wrong field type"
  );
}

// A schema file placed outside _types is treated as a resource, not a schema, but evaluate_resource still produces a value (a TdProductType)
#[test]
fn schema_in_root_dir_is_resource() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "schema_in_content.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a symbol");

  assert!(
    symbol.kind(&db).is_resource(),
    "schema file in content dir should be a resource symbol"
  );

  let result = evaluate_resource(&db, symbol);
  assert!(
    result.value(&db).is_some(),
    "should produce an object, diagnostics: {:?}",
    result.diagnostics(&db)
  );
  let obj = result.value(&db).unwrap();
  let schema_typ = obj
    .as_td_typ_obj()
    .and_then(|typ| typ.as_td_schema_typ())
    .expect("expected TdSchemaType");
  assert!(
    schema_typ.fields(&db).contains_key("title"),
    "should have title field"
  );
}

// Circular fref does not cause infinite recursion due to lazy evaluation
#[test]
fn circular_fref_does_not_panic() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "circular_a.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("should return a resource symbol");

  let result = evaluate_resource(&db, symbol);
  assert!(
    result.value(&db).is_some(),
    "circular fref should still produce an object"
  );

  // Access a non-fref field to verify the object works
  let obj = result.value(&db).unwrap();
  let name_obj = obj.get_owned_field(&db, "name").expect("should have name");
  let name_string = name_obj.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(name_string.value(&db), "Alice");
}

// Lazy field access: accessing the fref field evaluates the target on both sides
#[test]
fn lazy_fref_field_access() {
  let (db, project, file_a) = load_vault_fixture("evaluate/my_vault", "circular_a.td");
  let symbol_a = file_symbol(&db, project, file_a)
    .value(&db)
    .expect("should return a resource symbol");

  let result_a = evaluate_resource(&db, symbol_a);
  let alice = result_a.value(&db).unwrap();

  // Alice -> friend -> Bob
  let friend = alice
    .get_owned_field(&db, "friend")
    .expect("should have friend");
  let friend_name = friend
    .get_owned_field(&db, "name")
    .expect("friend should have name");
  let friend_name_string = friend_name.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(friend_name_string.value(&db), "Bob");

  // Bob -> friend -> Alice (circular, should not panic)
  let friend_of_friend = friend
    .get_owned_field(&db, "friend")
    .expect("Bob should have friend");
  let fof_name = friend_of_friend
    .get_owned_field(&db, "name")
    .expect("should have name");
  let fof_name_string = fof_name.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(fof_name_string.value(&db), "Alice");
}

// fref("file.td").prop evaluates the referenced resource and accesses a field on it
#[test]
fn fref_prop_accesses_field_on_referenced_resource() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "fref_prop.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");
  let result = evaluate_resource(&db, symbol);
  let obj = result.value(&db).expect("should produce an object");
  let result_field = obj
    .get_owned_field(&db, "result")
    .expect("should have result field");
  let string_obj = result_field.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(string_obj.value(&db), "Alice");
}

// self.field accesses a field on the current resource object
#[test]
fn self_ref_accesses_own_field() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "self_ref.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");
  let result = evaluate_resource(&db, symbol);
  let obj = result.value(&db).expect("should produce an object");
  let result_field = obj
    .get_owned_field(&db, "result")
    .expect("should have result field");
  let string_obj = result_field.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(string_obj.value(&db), "Alice");
}
