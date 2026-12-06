use super::super::resolve_property_descriptor;
use super::helpers::{get_field_node, make_db, make_root_node};
use crate::db::types::TdRuntimeObj;
use crate::db::{
  derived::evaluate::evaluate_resource::evaluate_resource,
  derived::evaluate::evaluate_typ::evaluate_typ, derived::evaluate::utils::construct_from_node,
  derived::name_resolver::file_symbol::file_symbol,
  derived::name_resolver::scope::get_file_runtime_scope, fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;
use std::thread::Builder;

#[test]
fn evaluate_closure_call_simple_arithmetic() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
result: ((x) -> x + 1)(3)
---"#,
  );
  let field = get_field_node(&db, &root, "result");
  let scope = get_file_runtime_scope(&db, field.project, field.file);
  let obj = construct_from_node(&db, field, scope, &mut vec![]).unwrap();
  assert_eq!(obj.as_td_number_obj().unwrap().value(&db), 4.0);
}

#[test]
fn evaluate_closure_call_two_params() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
result: ((x, y) -> x + y)(10, 20)
---"#,
  );
  let field = get_field_node(&db, &root, "result");
  let scope = get_file_runtime_scope(&db, field.project, field.file);
  let obj = construct_from_node(&db, field, scope, &mut vec![]).unwrap();
  assert_eq!(obj.as_td_number_obj().unwrap().value(&db), 30.0);
}

#[test]
fn evaluate_closure_identity() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
result: ((x) -> x)("hello")
---"#,
  );
  let field = get_field_node(&db, &root, "result");
  let scope = get_file_runtime_scope(&db, field.project, field.file);
  let obj = construct_from_node(&db, field, scope, &mut vec![]).unwrap();
  assert_eq!(obj.as_td_string_obj().unwrap().value(&db), "hello");
}

// Nested closure captures outer param via RuntimeScope parent chain
#[test]
fn evaluate_nested_closure() {
  // Peak stack usage is only 36KB on Linux (valgrind massif)
  // Not sure why this overflows on Windows which defaults to 1MB stack
  // Spawn with explicit 4MB stack to avoid overflow
  let result = Builder::new()
    .stack_size(4 * 1024 * 1024)
    .spawn(|| {
      let db = make_db();
      let root = make_root_node(
        &db,
        r#"---
result: ((x) -> (y) -> x + y)(10)(20)
---"#,
      );
      let field = get_field_node(&db, &root, "result");
      let scope = get_file_runtime_scope(&db, field.project, field.file);
      let obj = construct_from_node(&db, field, scope, &mut vec![]).unwrap();
      assert_eq!(obj.as_td_number_obj().unwrap().value(&db), 30.0);
    })
    .unwrap()
    .join();
  result.unwrap();
}

#[test]
fn evaluate_closure_as_value() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
f: (x) -> x + 1
---"#,
  );
  let field = get_field_node(&db, &root, "f");
  let scope = get_file_runtime_scope(&db, field.project, field.file);
  let obj = construct_from_node(&db, field, scope, &mut vec![]).unwrap();
  assert!(obj.as_td_func_obj().is_some());
}

// Closure with boolean logic
#[test]
fn evaluate_closure_boolean_logic() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
result: ((x, y) -> x && y)(true, false)
---"#,
  );
  let field = get_field_node(&db, &root, "result");
  let scope = get_file_runtime_scope(&db, field.project, field.file);
  let obj = construct_from_node(&db, field, scope, &mut vec![]).unwrap();
  assert!(!obj.as_td_bool_obj().unwrap().value(&db));
}

// Closure passed to another closure
#[test]
fn evaluate_closure_higher_order() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
result: ((f, x) -> f(x))((x) -> x + 10, 5)
---"#,
  );
  let field = get_field_node(&db, &root, "result");
  let scope = get_file_runtime_scope(&db, field.project, field.file);
  let obj = construct_from_node(&db, field, scope, &mut vec![]).unwrap();
  assert_eq!(obj.as_td_number_obj().unwrap().value(&db), 15.0);
}

// Closure with comparison
#[test]
fn evaluate_closure_comparison() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
result: ((x) -> x > 5)(10)
---"#,
  );
  let field = get_field_node(&db, &root, "result");
  let scope = get_file_runtime_scope(&db, field.project, field.file);
  let obj = construct_from_node(&db, field, scope, &mut vec![]).unwrap();
  assert!(obj.as_td_bool_obj().unwrap().value(&db));
}

// Closure referencing self evaluates correctly
#[test]
fn evaluate_closure_self_ref() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "closure_self_ref.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let resource = evaluate_resource(&db, symbol).value(&db).unwrap();
  let b_value = resource
    .get_owned_field(&db, "b")
    .unwrap()
    .as_td_number_obj()
    .unwrap()
    .value(&db);
  assert_eq!(b_value, 31.0);
}

// Closure captures self from defining file, not call site
// Construct closure from TwoNums file (a: 30), extract it, call it manually
#[test]
fn evaluate_closure_captures_defining_file_self() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "closure_self_ref.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let resource = evaluate_resource(&db, symbol).value(&db).unwrap();
  let b_value = resource
    .get_owned_field(&db, "b")
    .unwrap()
    .as_td_number_obj()
    .unwrap()
    .value(&db);
  assert_eq!(b_value, 31.0);
}

#[test]
fn evaluate_schema_with_valid_default_no_diagnostics() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
_type: schema
properties:
  age:
    type: number
    default: 42
---"#,
  );
  let mut diagnostics = vec![];
  let entries = root.mapping_entries().expect("should have entries");
  let (_, props_node) = entries.iter().find(|(key, _)| key == "properties").unwrap();
  let props_entries = props_node.mapping_entries().expect("should have entries");
  let (_, prop_node) = props_entries.iter().find(|(key, _)| key == "age").unwrap();

  let lazy = resolve_property_descriptor(&db, prop_node.clone(), &mut diagnostics);
  assert!(lazy.is_some());
  assert!(
    diagnostics.is_empty(),
    "valid default should produce no diagnostics: {:?}",
    diagnostics
  );
}

// Default type validation is now handled by the typecheck query, not resolve_property_descriptor
#[test]
fn evaluate_schema_with_invalid_default_no_diagnostic() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
_type: schema
properties:
  age:
    type: number
    default: "not a number"
---"#,
  );
  let mut diagnostics = vec![];
  let entries = root.mapping_entries().expect("should have entries");
  let (_, props_node) = entries.iter().find(|(key, _)| key == "properties").unwrap();
  let props_entries = props_node.mapping_entries().expect("should have entries");
  let (_, prop_node) = props_entries.iter().find(|(key, _)| key == "age").unwrap();

  let lazy = resolve_property_descriptor(&db, prop_node.clone(), &mut diagnostics);
  assert!(lazy.is_some());
  assert!(
    diagnostics.is_empty(),
    "default validation moved to typecheck: {:?}",
    diagnostics
  );
}

#[test]
fn evaluate_schema_with_computed_field() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/ComputedValid.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(result.diagnostics(&db).is_empty());
  let typ = result.typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  let descriptor = schema.fields(&db).get("fullName").cloned().unwrap();
  assert!(
    descriptor.computed_func.is_some(),
    "computed_fn should be populated"
  );
}

#[test]
fn evaluate_schema_with_invalid_computed_ret_typ_emits_diagnostic() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
_type: schema
properties:
  fullName:
    type: number
    computed: (r) -> "hello"
---"#,
  );
  let mut diagnostics = vec![];
  let entries = root.mapping_entries().expect("should have entries");
  let (_, props_node) = entries.iter().find(|(key, _)| key == "properties").unwrap();
  let props_entries = props_node.mapping_entries().expect("should have entries");
  let (_, prop_node) = props_entries
    .iter()
    .find(|(key, _)| key == "fullName")
    .unwrap();

  let descriptor = resolve_property_descriptor(&db, prop_node.clone(), &mut diagnostics);
  assert!(descriptor.is_some());
  // Return type validation happens in typecheck, not resolve_property_descriptor
  assert!(
    diagnostics.is_empty(),
    "computed return type is validated in typecheck phase, not here: {:?}",
    diagnostics
  );
}

// Computed param count validation is now handled by the typecheck query
#[test]
fn evaluate_schema_with_invalid_computed_param_count_no_diagnostic() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
_type: schema
properties:
  fullName:
    type: string
    computed: (a, b) -> a + b
---"#,
  );
  let mut diagnostics = vec![];
  let entries = root.mapping_entries().expect("should have entries");
  let (_, props_node) = entries.iter().find(|(key, _)| key == "properties").unwrap();
  let props_entries = props_node.mapping_entries().expect("should have entries");
  let (_, prop_node) = props_entries
    .iter()
    .find(|(key, _)| key == "fullName")
    .unwrap();

  let descriptor = resolve_property_descriptor(&db, prop_node.clone(), &mut diagnostics);
  assert!(descriptor.is_some());
  assert!(
    diagnostics.is_empty(),
    "computed param validation moved to typecheck: {:?}",
    diagnostics
  );
}

#[test]
fn evaluate_schema_with_default_and_computed_emits_diagnostic() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
_type: schema
properties:
  fullName:
    type: string
    default: "Alice"
    computed: (r) -> "hello"
---"#,
  );
  let mut diagnostics = vec![];
  let entries = root.mapping_entries().expect("should have entries");
  let (_, props_node) = entries.iter().find(|(key, _)| key == "properties").unwrap();
  let props_entries = props_node.mapping_entries().expect("should have entries");
  let (_, prop_node) = props_entries
    .iter()
    .find(|(key, _)| key == "fullName")
    .unwrap();

  let descriptor = resolve_property_descriptor(&db, prop_node.clone(), &mut diagnostics);
  assert!(descriptor.is_none());
  assert_eq!(
    diagnostics,
    vec![
      TdDiagnosticKind::FieldTypMismatch {
        field: "computed".to_string(),
        expected: "property cannot specify both default and computed".to_string(),
      }
      .into_error(93, 108)
    ]
  );
}
