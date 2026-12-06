use crate::db::{
  derived::parse_file::parse_file, derived::typechecker::typecheck::typecheck,
  fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;

#[test]
fn typecheck_math_field_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_math.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "math field should typecheck: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_markdown_body_with_interpolation() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_markdown.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "markdown body should typecheck: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_date_time_fields_accept_quoted_strings() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_event.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "date/time fields should accept strings: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_string_with_inline_math_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "math_in_string.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "string with inline math: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_string_with_multiple_inline_math_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "math_mixed_string.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "multiple inline math: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_math_only_string_as_math_field() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "math_only_string.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "math-only string: {:?}",
    result.diagnostics(&db)
  );
}

// ${fref("file.td").validField} in markdown body should typecheck cleanly
#[test]
fn typecheck_md_body_fref_valid_field_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "md_body_fref_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "fref().validField in markdown body should typecheck cleanly: {:?}",
    result.diagnostics(&db)
  );
}

// ${fref("file.td").nonexistentField} in markdown body should emit UnknownField
#[test]
fn typecheck_md_body_fref_unknown_field_has_diagnostic() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "md_body_fref_unknown_field.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnknownField { .. },
        ..
      }
    )),
    "fref().nonexistentField in markdown body should emit UnknownField: {:?}",
    result.diagnostics(&db)
  );
}

// ${1 + 2} in markdown body should typecheck cleanly
#[test]
fn typecheck_md_body_valid_arithmetic_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "md_body_valid_arithmetic.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "valid arithmetic in markdown body should have no errors: {:?}",
    result.diagnostics(&db)
  );
}

// ${1 + true} in markdown body should emit OperandTypMismatch
#[test]
fn typecheck_md_body_binary_wrong_operand_has_diagnostic() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "md_body_binary_wrong_operand.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::OperandTypMismatch { .. },
        ..
      }
    )),
    "1 + true in markdown body should emit OperandTypMismatch: {:?}",
    result.diagnostics(&db)
  );
}

// ${-"hello"} in markdown body should emit OperandTypMismatch
#[test]
fn typecheck_md_body_prefix_wrong_operand_has_diagnostic() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "md_body_prefix_wrong_operand.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::OperandTypMismatch { .. },
        ..
      }
    )),
    "prefix minus on string in markdown body should emit OperandTypMismatch: {:?}",
    result.diagnostics(&db)
  );
}
