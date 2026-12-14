use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::typecheck::typecheck;
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::evaluate::render_resource;
use crate::tests::utils::fixture::load_local_vault;

/* optional fields */

// string? field accepts null and evaluates it to TdNullObj
#[test]
fn optional_field_should_accept_null() {
  let (db, project, file) = load_local_vault(file!(), "fixtures/null_type", "with_null.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: WithOptional {
  _content: ""
  _type: type(WithOptional)
  name: "Alice"
  nickname: null
}
(no diagnostics)"#
  );
}

// string? field accepts a string value
#[test]
fn optional_field_should_accept_value() {
  let (db, project, file) = load_local_vault(file!(), "fixtures/null_type", "with_value.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: WithOptional {
  _content: ""
  _type: type(WithOptional)
  name: "Bob"
  nickname: "Bobby"
}
(no diagnostics)"#
  );
}

// omitting a string? field does not prevent the resource from evaluating
#[test]
fn optional_field_should_allow_omission() {
  let (db, project, file) = load_local_vault(file!(), "fixtures/null_type", "without_optional.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: WithOptional {
  _content: ""
  _type: type(WithOptional)
  name: "Charlie"
}
(no diagnostics)"#
  );
}

// string? field with a wrong type produces a typecheck diagnostic
#[test]
fn optional_field_should_reject_wrong_type() {
  let (db, project, file) = load_local_vault(file!(), "fixtures/null_type", "wrong_type.td");
  let root_node = parse_file(&db, project, file).get().value(&db).ast.clone();
  let result = typecheck(&db, root_node).get();
  let output = format_diagnostics(&result.value(&db).diagnostics, None);
  assert_eq!(
    output,
    r#"[field-typ-mismatch] Field 'nickname' type mismatch: expected null | string"#
  );
}

// _type: Schema? produces an UnresolvedSchema diagnostic
#[test]
fn nullable_type_reference_should_produce_unresolved_schema_diagnostic() {
  let (db, project, file) = load_local_vault(file!(), "fixtures/null_type", "nullable_type_ref.td");
  let root_node = parse_file(&db, project, file).get().value(&db).ast.clone();
  let result = typecheck(&db, root_node).get();
  let output = format_diagnostics(&result.value(&db).diagnostics, None);
  assert_eq!(
    output,
    r#"[unresolved-schema] Cannot resolve type ' WithOptional?'"#
  );
}

// omitted optional field evaluates to TdNullObj at runtime
#[test]
fn omitted_optional_field_should_evaluate_to_null() {
  let (db, project, file) = load_local_vault(file!(), "fixtures/null_type", "without_optional.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = render_resource(&db, symbol, false);
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: WithOptional {
  _content: ""
  _type: type(WithOptional)
  name: "Charlie"
}
(no diagnostics)"#
  );
}
