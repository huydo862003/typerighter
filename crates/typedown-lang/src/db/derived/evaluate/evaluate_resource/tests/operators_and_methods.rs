use super::helpers::{get_bool_field, get_number_field};
use crate::db::types::TdRuntimeObj;
use crate::db::{
  derived::evaluate::evaluate_node::evaluate_node,
  derived::evaluate::evaluate_resource::evaluate_resource,
  derived::name_resolver::file_symbol::file_symbol,
  derived::name_resolver::scope::get_file_runtime_scope, derived::parse_file::parse_file,
  fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;
use std::collections::BTreeMap;

// string.to_string() returns the same string value
#[test]
fn string_to_string_produces_same_value() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "str_method_call.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");
  let result = evaluate_resource(&db, symbol);
  let obj = result.value(&db).expect("should produce an object");
  let result_field = obj
    .get_owned_field(&db, "result")
    .expect("should have result field");
  let string_obj = result_field.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(string_obj.value(&db), "hello");
}

// num.to_string() returns the decimal representation, without trailing .0 for integers
#[test]
fn number_to_string_produces_string_repr() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "num_method_call.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");
  let result = evaluate_resource(&db, symbol);
  let obj = result.value(&db).expect("should produce an object");
  let result_field = obj
    .get_owned_field(&db, "result")
    .expect("should have result field");
  let string_obj = result_field.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(string_obj.value(&db), "42");
}

// bool.to_string() returns "true" or "false"
#[test]
fn bool_to_string_produces_string_repr() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "bool_method_call.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");
  let result = evaluate_resource(&db, symbol);
  let obj = result.value(&db).expect("should produce an object");
  let result_field = obj
    .get_owned_field(&db, "result")
    .expect("should have result field");
  let string_obj = result_field.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(string_obj.value(&db), "true");
}

// String interpolation evaluates embedded expressions and concatenates the parts
#[test]
fn string_interpolation_evaluates_expr_parts() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "str_interp.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .expect("file_symbol should return a resource symbol");
  let result = evaluate_resource(&db, symbol);
  let obj = result.value(&db).expect("should produce an object");
  let result_field = obj
    .get_owned_field(&db, "result")
    .expect("should have result field");
  let string_obj = result_field.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(string_obj.value(&db), "hello 42");
}

// 1 + 2 evaluates to 3
#[test]
fn binary_add_evaluates_to_sum() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "binary_valid.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  assert_eq!(get_number_field(&db, &obj, "result"), 3.0);
}

// -, *, /, %, ** all produce the expected numeric result
#[test]
fn arithmetic_ops_evaluate_correctly() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "arithmetic_ops.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  assert_eq!(get_number_field(&db, &obj, "sub"), 7.0);
  assert_eq!(get_number_field(&db, &obj, "mul"), 12.0);
  assert_eq!(get_number_field(&db, &obj, "div"), 2.5);
  assert_eq!(get_number_field(&db, &obj, "mod"), 1.0);
  assert_eq!(get_number_field(&db, &obj, "pow"), 256.0);
}

// Unary - negates the number
#[test]
fn unary_negation_evaluates_correctly() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "unary_valid.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  assert_eq!(get_number_field(&db, &obj, "result"), -42.0);
}

// <, >, ==, !=, <=, >= all produce bool results for numeric operands
#[test]
fn comparison_ops_evaluate_correctly() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "comparison_ops.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  assert!(get_bool_field(&db, &obj, "lt"));
  assert!(get_bool_field(&db, &obj, "gt"));
  assert!(get_bool_field(&db, &obj, "eq"));
  assert!(get_bool_field(&db, &obj, "ne"));
  assert!(get_bool_field(&db, &obj, "le"));
  assert!(get_bool_field(&db, &obj, "ge"));
}

// && and || produce the expected bool result
#[test]
fn logical_ops_evaluate_correctly() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "logical_ops.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  assert!(!get_bool_field(&db, &obj, "and_false"));
  assert!(get_bool_field(&db, &obj, "or_true"));
}

// Unary + is identity
// ~ is logical not (falsy: null/false; truthy: everything else)
#[test]
fn unary_extras_evaluate_correctly() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "unary_extras.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  assert_eq!(get_number_field(&db, &obj, "pos"), 5.0);
  assert!(get_bool_field(&db, &obj, "logical_not_false"));
  assert!(!get_bool_field(&db, &obj, "logical_not_true"));
  assert!(!get_bool_field(&db, &obj, "logical_not_num"));
}

// String comparison operators work lexicographically
#[test]
fn string_comparison_evaluates_correctly() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "str_comparison.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  assert!(get_bool_field(&db, &obj, "eq"));
  assert!(get_bool_field(&db, &obj, "ne"));
  assert!(get_bool_field(&db, &obj, "lt"));
}

// list[n] evaluates the list and returns the nth element
#[test]
fn list_index_evaluates_correctly() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "list_index.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  assert_eq!(get_number_field(&db, &obj, "result"), 20.0);
}

// out-of-bounds index on list and string evaluates to undefined and emits a diagnostic
#[test]
fn index_out_of_bounds_emits_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "index_oob.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let root_node = root_node;

  // Extract field nodes from the top-level mapping
  let entries = root_node
    .mapping_entries()
    .expect("expected mapping at top level");
  let field_nodes: BTreeMap<_, _> = entries.into_iter().collect();

  let file_scope = get_file_runtime_scope(&db, project, file);
  let list_result = evaluate_node(&db, field_nodes["list_oob"].clone(), file_scope);
  assert!(
    list_result.value(&db).is_none(),
    "list OOB should be undefined"
  );
  assert!(
    list_result
      .diagnostics(&db)
      .iter()
      .any(|diagnostic| matches!(
        diagnostic,
        TdDiagnostic {
          kind: TdDiagnosticKind::IndexOutOfBounds {
            index: 99,
            length: 3,
            ..
          },
          ..
        }
      )),
    "expected IndexOutOfBounds(99, 3) for list, got: {:?}",
    list_result.diagnostics(&db)
  );

  let string_result = evaluate_node(&db, field_nodes["str_oob"].clone(), file_scope);
  assert!(
    string_result.value(&db).is_none(),
    "string OOB should be undefined"
  );
  assert!(
    string_result
      .diagnostics(&db)
      .iter()
      .any(|diagnostic| matches!(
        diagnostic,
        TdDiagnostic {
          kind: TdDiagnosticKind::IndexOutOfBounds {
            index: 99,
            length: 5,
            ..
          },
          ..
        }
      )),
    "expected IndexOutOfBounds(99, 5) for string, got: {:?}",
    string_result.diagnostics(&db)
  );
}

// string[n] returns the nth character as a string
#[test]
fn string_index_evaluates_correctly() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "str_index.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let result = obj.get_owned_field(&db, "result").unwrap();
  let string_obj = result.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(string_obj.value(&db), "e");
}

// Tag expressions like !str "Alice" strip the tag and evaluate the inner value
#[test]
fn tag_expr_strips_tag_and_evaluates_inner() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "tag_expr.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let name = obj.get_owned_field(&db, "name").unwrap();
  let name_string = name.as_td_string_obj().expect("expected TdStrObj");
  assert_eq!(name_string.value(&db), "Alice");
  assert_eq!(get_number_field(&db, &obj, "age"), 30.0);
}
