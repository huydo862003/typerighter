use super::parse_expr_with_diagnostics;
use crate::syntax::diagnostic::*;
use crate::syntax::syntax_kind::SyntaxKind;

// Dangling param list without -> emits diagnostic
#[test]
fn parse_dangling_param_list() {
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

// Empty param list without -> emits diagnostic
#[test]
fn parse_dangling_empty_param_list() {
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

// Dangling param list with trailing whitespace emits diagnostic
#[test]
fn parse_dangling_param_list_with_whitespace() {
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

// Dangling param list as LHS of binary expression emits diagnostic
#[test]
fn parse_dangling_param_list_as_lhs() {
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

// Dangling param list as RHS of binary expression emits diagnostic
#[test]
fn parse_dangling_param_list_as_rhs() {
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

// Unclosed param list missing closing paren emits UnclosedParamList
#[test]
fn parse_unclosed_param_list() {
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
fn parse_unclosed_empty_param_list() {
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

// Non-identifier in param list emits diagnostic
#[test]
fn parse_closure_non_ident_param() {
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

// Expression in single-param paren emits diagnostic
#[test]
fn parse_closure_expr_param() {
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

// Invalid LHS like a number literal emits diagnostic
#[test]
fn parse_closure_invalid_lhs() {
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

// Valid single-param closure has no closure diagnostics
#[test]
fn parse_closure_valid_single_param_no_diagnostic() {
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

// Valid multi-param closure has no closure diagnostics
#[test]
fn parse_closure_valid_multi_param_no_diagnostic() {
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

// Bare identifier as closure param is valid
#[test]
fn parse_closure_bare_ident_no_diagnostic() {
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
