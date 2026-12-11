use crate::db::TypedownDatabase;
use crate::db::derived::name_resolver::resolve::resolve;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{File, Project, ProjectRedNode};
use crate::syntax::diagnostic::*;
use crate::syntax::parse::tests::utils::parse;
use crate::syntax::red::RedNode;
use crate::tests::utils::fixture::load_vault_fixture;

fn make_root_node(
  _db: &TypedownDatabase,
  project: Project,
  file: File,
  src: &str,
) -> ProjectRedNode {
  let (root, _) = parse(src);
  let red_root = RedNode::new_root(root.as_node().unwrap().clone());
  ProjectRedNode::new(project, file, red_root)
}

/* closure params */

#[test]
fn resolve_closure_params_are_not_unresolved() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let project_node = make_root_node(
    &db,
    project,
    file,
    r#"---
fn: (a, b) -> a + b
---"#,
  );

  let result = resolve(&db, project_node);
  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    diagnostics.is_empty(),
    "closure parameters 'a' and 'b' should resolve cleanly, got: {:?}",
    diagnostics
  );
}

#[test]
fn resolve_closure_unresolved_ident_emits_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let project_node = make_root_node(
    &db,
    project,
    file,
    r#"---
fn: (a) -> a + missing_variable
---"#,
  );

  let result = resolve(&db, project_node);
  let diagnostics = result.value(&db).diagnostics.clone();
  assert_eq!(diagnostics.len(), 1);
  match &diagnostics[0] {
    TdDiagnostic {
      kind: TdDiagnosticKind::UnresolvedIdentifier { name, .. },
      ..
    } => {
      assert_eq!(name.trim(), "missing_variable");
    }
    diagnostic => panic!(
      "expected UnresolvedIdentifier diagnostic, got: {:?}",
      diagnostic
    ),
  }
}

/* imports */

#[test]
fn resolve_bare_import_path_emits_invalid_import_path() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let project_node = make_root_node(
    &db,
    project,
    file,
    r#"---
_imports:
  missing: "_partials/nonexistent.td"
name: missing.foo
---"#,
  );

  let result = resolve(&db, project_node);
  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::InvalidImportPath { .. },
        ..
      }
    )),
    "bare import path should emit InvalidImportPath, got: {:?}",
    diagnostics
  );
}

#[test]
fn resolve_unresolved_import_emits_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let project_node = make_root_node(
    &db,
    project,
    file,
    r#"---
_imports:
  missing: "./_partials/nonexistent.td"
name: missing.foo
---"#,
  );

  let result = resolve(&db, project_node);
  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnresolvedImport { .. },
        ..
      }
    )),
    "should have UnresolvedImport diagnostic, got: {:?}",
    diagnostics
  );
}

/* fref in YAML */

// fref("nonexistent.td") in YAML frontmatter should emit UnresolvedFileRef
#[test]
fn resolve_fref_nonexistent_in_yaml_emits_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let project_node = make_root_node(
    &db,
    project,
    file,
    r#"---
value: fref("./nonexistent_file_that_does_not_exist.td")
---"#,
  );

  let result = resolve(&db, project_node);
  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnresolvedFileRef { .. },
        ..
      }
    )),
    "fref() in YAML with nonexistent path should emit UnresolvedFileRef, got: {:?}",
    diagnostics
  );
}

// fref("valid_person.td") in YAML frontmatter should not emit any diagnostic
#[test]
fn resolve_fref_existing_in_yaml_is_clean() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "with_fref.td");
  let root = parse_file(&db, project, file).value(&db).ast.clone();
  let result = resolve(&db, root);
  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    !diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnresolvedFileRef { .. },
        ..
      }
    )),
    "fref() in YAML with existing path should not emit UnresolvedFileRef, got: {:?}",
    diagnostics
  );
}

/* fref in markdown body */

// fref("nonexistent.td") in a markdown body interpolation should emit UnresolvedFileRef
#[test]
fn resolve_fref_nonexistent_in_markdown_body_emits_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let project_node = make_root_node(
    &db,
    project,
    file,
    r#"---
---
${fref("./nonexistent_file_that_does_not_exist.td")}"#,
  );

  let result = resolve(&db, project_node);
  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnresolvedFileRef { .. },
        ..
      }
    )),
    "fref() in markdown body with nonexistent path should emit UnresolvedFileRef, got: {:?}",
    diagnostics
  );
}

// fref("bare/path.td") without a leading / or ./ should emit InvalidFrefPath
#[test]
fn resolve_fref_bare_path_emits_invalid_fref_path() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let project_node = make_root_node(
    &db,
    project,
    file,
    r#"---
value: fref("bare/path.td")
---"#,
  );
  let result = resolve(&db, project_node);
  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::InvalidFrefPath { .. },
        ..
      }
    )),
    "fref() with bare path should emit InvalidFrefPath, got: {:?}",
    diagnostics
  );
}
