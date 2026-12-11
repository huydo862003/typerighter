use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::typecheck::typecheck;
use crate::tests::utils::diagnostic::render_diagnostics;
use crate::tests::utils::fixture::load_relative_vault;

// missing a field with a default value does not produce a MissingRequiredField diagnostic
#[test]
fn default_field_should_not_produce_diagnostic_when_missing() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "default_resource.td");
  let root_node = parse_file(&db, project, file).value(&db).ast.clone();
  let result = typecheck(&db, root_node);
  let output = format!(
    "diagnostics: {}",
    render_diagnostics(&result.value(&db).diagnostics.clone())
  );
  assert_eq!(output, r#"diagnostics: []"#);
}
