use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::typecheck::typecheck;
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::load_local_vault;

/* required fields */

// missing a required field produces a MissingRequiredField diagnostic
#[test]
fn required_field_should_produce_diagnostic_when_missing() {
  let (db, project, file) = load_local_vault(file!(), "fixtures/null_type", "missing_required.td");
  let root_node = parse_file(&db, project, file).get().value(&db).ast.clone();
  let result = typecheck(&db, root_node).get();
  let output = format_diagnostics(&result.value(&db).diagnostics, None);
  assert_eq!(
    output,
    r#"[missing-required-field] Missing required field 'name'"#
  );
}

// missing a nullable field does not produce a MissingRequiredField diagnostic
#[test]
fn nullable_field_should_not_produce_diagnostic_when_missing() {
  let (db, project, file) = load_local_vault(file!(), "fixtures/null_type", "missing_required.td");
  let root_node = parse_file(&db, project, file).get().value(&db).ast.clone();
  let result = typecheck(&db, root_node).get();
  let output = format_diagnostics(&result.value(&db).diagnostics, None);
  assert_eq!(
    output,
    r#"[missing-required-field] Missing required field 'name'"#
  );
}
