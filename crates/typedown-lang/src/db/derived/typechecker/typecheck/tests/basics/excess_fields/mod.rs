use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::typecheck::typecheck;
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typecheck::typecheck_file;

fn typecheck_file_spans(caller_file: &str, subdir: &str, file: &str) -> String {
  let (db, project, td_file) = load_local_vault(caller_file, subdir, file);
  let source = td_file
    .value(&db)
    .handle
    .read_to_string()
    .expect("should read fixture file");
  let root_node = parse_file(&db, project, td_file)
    .get()
    .value(&db)
    .ast
    .clone();
  let result = typecheck(&db, root_node).get();
  format_diagnostics(&result.value(&db).diagnostics, Some(&source))
}

/* excess field detection */

#[test]
// field not declared on schema emits unknown-field
fn typecheck_should_flag_excess_field_as_unknown() {
  let input = "excess_field.td";
  let expected_output = r#"[unresolved-schema] Cannot resolve type ' Alice'
[unknown-field] Unknown field 'favorite_color' on type 'Person'"#;
  let output = typecheck_file(file!(), "fixture", input);
  assert_eq!(output, expected_output);
}

/* diagnostic span */

#[test]
// unknown-field diagnostic range covers the key name, not the value
fn typecheck_should_highlight_key_not_value_for_excess_field() {
  let input = "excess_field.td";
  let expected_output = r#"[unresolved-schema] 24..29 "Alice": Cannot resolve type ' Alice'
[unknown-field] 38..52 "favorite_color": Unknown field 'favorite_color' on type 'Person'"#;
  let output = typecheck_file_spans(file!(), "fixture", input);
  assert_eq!(output, expected_output);
}
