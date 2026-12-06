use super::parse_expr_with_diagnostics;
use crate::syntax::diagnostic::*;
use crate::syntax::syntax_kind::SyntaxKind;
use expect_test::expect;

#[test]
fn error_missing_operand() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("1 +");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (NumberLit
            " "
            "1")
          " "
          "+"
          (PrimaryExpr)))"#]]
  .assert_eq(&tree);
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::PrimaryExpr,
        ..
      },
      ..
    }
  )));
}

#[test]
fn error_unclosed_paren() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("(1");
  expect![[r#"
      (YamlMappingEntryValue
        (ParenExpr
          " "
          "("
          (NumberLit
            "1")
          "\n"
          ""
          (Error
            "---")))"#]]
  .assert_eq(&tree);
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::RParen,
        ..
      },
      ..
    }
  )));
}

#[test]
fn error_unclosed_list() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("[1, 2");
  expect![[r#"
      (YamlMappingEntryValue
        (ListLit
          " "
          "["
          (ListItem
            (NumberLit
              "1"))
          ","
          (ListItem
            (NumberLit
              " "
              "2"))))"#]]
  .assert_eq(&tree);
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::RBracket
      },
      ..
    }
  )));
}

#[test]
fn error_unclosed_dict() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("{a: 1");
  expect![[r#"
      (YamlMappingEntryValue
        (DictLit
          " "
          "{"
          (DictEntry
            (DictEntryKey
              "a")
            ":"
            (DictEntryValue
              (NumberLit
                " "
                "1")))))"#]]
  .assert_eq(&tree);
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::RBrace
      },
      ..
    }
  )));
}

#[test]
fn error_unclosed_string() {
  let (tree, diagnostics) = parse_expr_with_diagnostics(r#""hello"#);
  expect![[r#"
      (YamlMappingEntryValue
        (StringLit
          " "
          "\""
          "hello"))"#]]
  .assert_eq(&tree);
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::UnterminatedString,
      ..
    }
  )));
}

#[test]
fn error_missing_value_in_mapping() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("{a:}");
  expect![[r#"
      (YamlMappingEntryValue
        (DictLit
          " "
          "{"
          (DictEntry
            (DictEntryKey
              "a")
            ":"
            (DictEntryValue))
          "}"))"#]]
  .assert_eq(&tree);
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::DictEntryValue,
        ..
      },
      ..
    }
  )));
}

#[test]
fn error_extra_comma_in_list() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("[1,,2]");
  expect![[r#"
      (YamlMappingEntryValue
        (ListLit
          " "
          "["
          (ListItem
            (NumberLit
              "1"))
          ","
          (ListItem
            (PrimaryExpr))
          ","
          (ListItem
            (NumberLit
              "2"))
          "]"))"#]]
  .assert_eq(&tree);
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::PrimaryExpr,
        ..
      },
      ..
    }
  )));
}

#[test]
fn error_empty_expression() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("");
  expect![["(YamlMappingEntryValue)"]].assert_eq(&tree);
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::YamlMappingEntryValue,
        ..
      },
      ..
    }
  )));
}
