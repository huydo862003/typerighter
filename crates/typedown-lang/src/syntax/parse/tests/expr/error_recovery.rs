use super::parse_expr_with_diagnostics;
use crate::syntax::diagnostic::*;
use crate::syntax::syntax_kind::SyntaxKind;

/* missing operand */

// Missing right operand of binary expr produces empty PrimaryExpr and diagnostic
#[test]
fn parse_expr_should_produce_missing_primary_expr_node_for_incomplete_binary_expr() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("1 +");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (BinaryExpr
    (NumberLit
      " "
      "1")
    " "
    "+"
    (PrimaryExpr)))"#
  );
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

/* unclosed delimiters */

// Unclosed paren produces ParenExpr with error node and diagnostic
#[test]
fn parse_expr_should_produce_error_node_for_unclosed_paren() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("(1");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (ParenExpr
    " "
    "("
    (NumberLit
      "1")
    "\n"
    ""
    (Error
      "---")))"#
  );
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

// Unclosed list produces ListLit without closing bracket and diagnostic
#[test]
fn parse_expr_should_produce_unclosed_list_lit_for_missing_bracket() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("[1, 2");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "2"))))"#
  );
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

// Unclosed dict produces DictLit without closing brace and diagnostic
#[test]
fn parse_expr_should_produce_unclosed_dict_lit_for_missing_brace() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("{a: 1");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
          "1")))))"#
  );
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

// Unclosed string produces StringLit without closing quote and diagnostic
#[test]
fn parse_expr_should_produce_unclosed_string_lit_for_unterminated_string() {
  let (tree, diagnostics) = parse_expr_with_diagnostics(r#""hello"#);
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (StringLit
    " "
    "\""
    "hello"))"#
  );
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::UnterminatedString,
      ..
    }
  )));
}

/* missing values */

// Dict entry with missing value produces empty DictEntryValue and diagnostic
#[test]
fn parse_expr_should_produce_empty_dict_entry_value_for_missing_dict_value() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("{a:}");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (DictLit
    " "
    "{"
    (DictEntry
      (DictEntryKey
        "a")
      ":"
      (DictEntryValue))
    "}"))"#
  );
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

// Extra comma in list produces empty PrimaryExpr item and diagnostic
#[test]
fn parse_expr_should_produce_empty_list_item_for_double_comma_in_list() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("[1,,2]");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
    "]"))"#
  );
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

// Empty input produces empty YamlMappingEntryValue and diagnostic
#[test]
fn parse_expr_should_produce_empty_entry_value_for_empty_input() {
  let (tree, diagnostics) = parse_expr_with_diagnostics("");
  assert_eq!(tree, "(YamlMappingEntryValue)");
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
