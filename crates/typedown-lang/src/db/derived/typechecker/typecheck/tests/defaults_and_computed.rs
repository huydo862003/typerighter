use crate::db::{
  derived::parse_file::parse_file, derived::typechecker::typecheck::typecheck,
  fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;

#[test]
fn typecheck_default_field_can_be_omitted() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "default_field_omitted.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "omitting a field with default should not error: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_computed_field_can_be_omitted() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "computed_field_omitted.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "omitting a computed field should not error: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_computed_wrong_return_type() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/ComputedWrongReturn.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  let has_mismatch = result
    .diagnostics(&db)
    .iter()
    .any(|diagnostic| diagnostic.code_str() == "field-typ-mismatch");
  assert!(
    has_mismatch,
    "computed with wrong return type should produce field-typ-mismatch: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_computed_vault_query_no_errors() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/ComputedVaultQuery.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "computed field with vault query should produce no type errors: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_computed_body_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/ComputedBodyValid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "computed (r) -> r.a + r.b should pass: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_computed_body_invalid_operand() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/ComputedBodyInvalid.td");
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
    "computed (r) -> r.a + \"hello\" should report operand mismatch: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_computed_body_unknown_field() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/ComputedBodyUnknownField.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnknownField { field, .. },
        ..
      } if field == "nonexistent"
    )),
    "computed (r) -> r.nonexistent should report unknown field: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_computed_body_wrong_arg_count() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/ComputedBodyWrongArgCount.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::WrongArgCount { .. },
        ..
      }
    )),
    "to_string(1, 2) should report wrong arg count: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_default_expr_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/DefaultExprValid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "default: 1 + 2 for number field should pass: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_default_expr_invalid() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/DefaultExprInvalid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(
      |diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::FieldTypMismatch { field, .. }, .. } if field == "default")
    ),
    "default: 1 + 2 for string field should report field-typ-mismatch: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_default_expr_body_invalid() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/DefaultExprBodyInvalid.td");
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
    "default: 1 + true should report operand mismatch: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_default_literal_mismatch() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/DefaultInvalid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(
      |diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::FieldTypMismatch { field, .. }, .. } if field == "default")
    ),
    "default: 123 for string field should report field-typ-mismatch: {:?}",
    result.diagnostics(&db)
  );
}
