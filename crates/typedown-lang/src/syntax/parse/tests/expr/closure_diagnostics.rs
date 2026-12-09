use super::parse_expr_with_diagnostics;
use crate::syntax::diagnostic::*;
use crate::syntax::syntax_kind::SyntaxKind;

/* dangling param list diagnostics */

// Dangling param list without -> emits DanglingParamList
#[test]
fn parse_expr_should_emit_dangling_param_list_for_param_list_without_arrow() {
  let (_, diagnostics) = parse_expr_with_diagnostics("(a, b)");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::DanglingParamList,
        ..
      }
    )),
    "expected DanglingParamList: {:?}",
    diagnostics
  );
}

// Empty param list without -> emits DanglingParamList
#[test]
fn parse_expr_should_emit_dangling_param_list_for_empty_param_list_without_arrow() {
  let (_, diagnostics) = parse_expr_with_diagnostics("()");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::DanglingParamList,
        ..
      }
    )),
    "expected DanglingParamList: {:?}",
    diagnostics
  );
}

// Dangling param list with trailing whitespace emits DanglingParamList
#[test]
fn parse_expr_should_emit_dangling_param_list_for_param_list_with_trailing_whitespace() {
  let (_, diagnostics) = parse_expr_with_diagnostics("(a, b)   ");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::DanglingParamList,
        ..
      }
    )),
    "expected DanglingParamList: {:?}",
    diagnostics
  );
}

// Dangling param list as LHS of binary expression emits DanglingParamList
#[test]
fn parse_expr_should_emit_dangling_param_list_as_lhs_of_binary_expr() {
  let (_, diagnostics) = parse_expr_with_diagnostics("(a, b) + 1");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::DanglingParamList,
        ..
      }
    )),
    "expected DanglingParamList: {:?}",
    diagnostics
  );
}

// Dangling param list as RHS of binary expression emits DanglingParamList
#[test]
fn parse_expr_should_emit_dangling_param_list_as_rhs_of_binary_expr() {
  let (_, diagnostics) = parse_expr_with_diagnostics("1 + (a, b)");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::DanglingParamList,
        ..
      }
    )),
    "expected DanglingParamList: {:?}",
    diagnostics
  );
}

/* unclosed param list diagnostics */

// Unclosed param list missing closing paren emits UnclosedParamList
#[test]
fn parse_expr_should_emit_unclosed_param_list_for_missing_closing_paren() {
  let (_, diagnostics) = parse_expr_with_diagnostics("(a, b");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnclosedParamList,
        ..
      }
    )),
    "expected UnclosedParamList for unclosed param list: {:?}",
    diagnostics
  );
}

// Unclosed empty param list `(` emits MissingSyntaxNode for PrimaryExpr
#[test]
fn parse_expr_should_emit_missing_primary_expr_for_bare_open_paren() {
  let (_, diagnostics) = parse_expr_with_diagnostics("(");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::MissingSyntaxNode {
          expected: SyntaxKind::PrimaryExpr,
          ..
        },
        ..
      }
    )),
    "expected MissingSyntaxNode(PrimaryExpr): {:?}",
    diagnostics
  );
}

/* invalid closure param diagnostics */

// Non-identifier in param list emits InvalidClosureParams
#[test]
fn parse_expr_should_emit_invalid_closure_params_for_number_literal_params() {
  let (_, diagnostics) = parse_expr_with_diagnostics("(1, 2) -> 3");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::InvalidClosureParams,
        ..
      }
    )),
    "expected InvalidClosureParams: {:?}",
    diagnostics
  );
}

// Expression in single-param paren emits InvalidClosureParams
#[test]
fn parse_expr_should_emit_invalid_closure_params_for_expr_in_paren_param() {
  let (_, diagnostics) = parse_expr_with_diagnostics("(1 + 2) -> 3");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::InvalidClosureParams,
        ..
      }
    )),
    "expected InvalidClosureParams: {:?}",
    diagnostics
  );
}

// Invalid LHS like a number literal emits InvalidClosureParams
#[test]
fn parse_expr_should_emit_invalid_closure_params_for_number_literal_lhs() {
  let (_, diagnostics) = parse_expr_with_diagnostics("42 -> 3");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::InvalidClosureParams,
        ..
      }
    )),
    "expected InvalidClosureParams: {:?}",
    diagnostics
  );
}

/* valid closure param non-diagnostics */

// Valid single-param closure has no InvalidClosureParams diagnostic
#[test]
fn parse_expr_should_not_emit_invalid_closure_params_for_valid_single_param() {
  let (_, diagnostics) = parse_expr_with_diagnostics("(x) -> x");
  assert!(
    !diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::InvalidClosureParams,
        ..
      }
    )),
    "unexpected InvalidClosureParams: {:?}",
    diagnostics
  );
}

// Valid multi-param closure has no InvalidClosureParams diagnostic
#[test]
fn parse_expr_should_not_emit_invalid_closure_params_for_valid_multi_param() {
  let (_, diagnostics) = parse_expr_with_diagnostics("(a, b) -> a");
  assert!(
    !diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::InvalidClosureParams,
        ..
      }
    )),
    "unexpected InvalidClosureParams: {:?}",
    diagnostics
  );
}

// Bare identifier as closure param has no InvalidClosureParams diagnostic
#[test]
fn parse_expr_should_not_emit_invalid_closure_params_for_bare_ident_param() {
  let (_, diagnostics) = parse_expr_with_diagnostics("x -> x");
  assert!(
    !diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::InvalidClosureParams,
        ..
      }
    )),
    "unexpected InvalidClosureParams: {:?}",
    diagnostics
  );
}
