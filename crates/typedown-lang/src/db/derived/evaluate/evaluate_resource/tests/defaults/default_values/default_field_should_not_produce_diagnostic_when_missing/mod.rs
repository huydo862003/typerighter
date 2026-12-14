use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::typecheck::typecheck;
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::load_local_vault;

// missing a field with a default value does not produce a MissingRequiredField diagnostic
#[test]
fn default_field_should_not_produce_diagnostic_when_missing() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "default_resource.td");
  let root_node = parse_file(&db, project, file).get().value(&db).ast.clone();
  let result = typecheck(&db, root_node).get();
  let output = format_diagnostics(&result.value(&db).diagnostics.clone(), None);
  assert_eq!(output, r#"(no diagnostics)"#);
}
