use super::parse_expr;
use expect_test::expect;

#[test]
fn parse_binary_expression() {
  let tree = parse_expr("1 + 2");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (NumberLit
            " "
            "1")
          " "
          "+"
          (NumberLit
            " "
            "2")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_parenthesized_expression() {
  let tree = parse_expr("(1)");
  expect![[r#"
      (YamlMappingEntryValue
        (ParenExpr
          " "
          "("
          (NumberLit
            "1")
          ")"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_subtraction() {
  let tree = parse_expr("3 - 1");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (NumberLit
            " "
            "3")
          " "
          "-"
          (NumberLit
            " "
            "1")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_multiplication() {
  let tree = parse_expr("2 * 3");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (NumberLit
            " "
            "2")
          " "
          "*"
          (NumberLit
            " "
            "3")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_division() {
  let tree = parse_expr("6 / 2");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (NumberLit
            " "
            "6")
          " "
          "/"
          (NumberLit
            " "
            "2")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_unary_negation() {
  let tree = parse_expr("-1");
  expect![[r#"
      (YamlMappingEntryValue
        (PrefixExpr
          " "
          "-"
          (NumberLit
            "1")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_postfix_question() {
  let tree = parse_expr("string?");
  expect![[r#"
      (YamlMappingEntryValue
        (PostfixExpr
          (IdentLit
            " "
            "string")
          "?"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_postfix_question_on_member_access() {
  let tree = parse_expr("a.b?");
  expect![[r#"
      (YamlMappingEntryValue
        (PostfixExpr
          (BinaryExpr
            (IdentLit
              " "
              "a")
            "."
            (IdentLit
              "b"))
          "?"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_postfix_question_on_index() {
  let tree = parse_expr("list[string]?");
  expect![[r#"
      (YamlMappingEntryValue
        (PostfixExpr
          (IndexExpr
            (IdentLit
              " "
              "list")
            "["
            (IdentLit
              "string")
            "]")
          "?"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_precedence_multiply_add() {
  let tree = parse_expr("1 + 2 * 3");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (NumberLit
            " "
            "1")
          " "
          "+"
          (BinaryExpr
            (NumberLit
              " "
              "2")
            " "
            "*"
            (NumberLit
              " "
              "3"))))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_nested_parens() {
  let tree = parse_expr("(1 + 2) * 3");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (ParenExpr
            " "
            "("
            (BinaryExpr
              (NumberLit
                "1")
              " "
              "+"
              (NumberLit
                " "
                "2"))
            ")")
          " "
          "*"
          (NumberLit
            " "
            "3")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_complex_expression() {
  let tree = parse_expr("f(1 + 2, [3])");
  expect![[r#"
      (YamlMappingEntryValue
        (CallExpr
          (IdentLit
            " "
            "f")
          "("
          (BinaryExpr
            (NumberLit
              "1")
            " "
            "+"
            (NumberLit
              " "
              "2"))
          ","
          (ListLit
            " "
            "["
            (ListItem
              (NumberLit
                "3"))
            "]")
          ")"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_left_associative_addition() {
  let tree = parse_expr("1 + 2 + 3");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (BinaryExpr
            (NumberLit
              " "
              "1")
            " "
            "+"
            (NumberLit
              " "
              "2"))
          " "
          "+"
          (NumberLit
            " "
            "3")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_left_associative_subtraction() {
  let tree = parse_expr("5 - 3 - 1");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (BinaryExpr
            (NumberLit
              " "
              "5")
            " "
            "-"
            (NumberLit
              " "
              "3"))
          " "
          "-"
          (NumberLit
            " "
            "1")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_multiply_before_subtract() {
  let tree = parse_expr("5 - 2 * 3");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (NumberLit
            " "
            "5")
          " "
          "-"
          (BinaryExpr
            (NumberLit
              " "
              "2")
            " "
            "*"
            (NumberLit
              " "
              "3"))))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_divide_before_add() {
  let tree = parse_expr("1 + 6 / 2");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (NumberLit
            " "
            "1")
          " "
          "+"
          (BinaryExpr
            (NumberLit
              " "
              "6")
            " "
            "/"
            (NumberLit
              " "
              "2"))))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_unary_minus_in_binary() {
  let tree = parse_expr("-1 + 2");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (PrefixExpr
            " "
            "-"
            (NumberLit
              "1"))
          " "
          "+"
          (NumberLit
            " "
            "2")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_unary_minus_right_side() {
  let tree = parse_expr("1 + -2");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (NumberLit
            " "
            "1")
          " "
          "+"
          (PrefixExpr
            " "
            "-"
            (NumberLit
              "2"))))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_comparison() {
  let tree = parse_expr("1 == 2");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (NumberLit
            " "
            "1")
          " "
          "=="
          (NumberLit
            " "
            "2")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_logical_and() {
  let tree = parse_expr("true && false");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (IdentLit
            " "
            "true")
          " "
          "&&"
          (IdentLit
            " "
            "false")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_precedence() {
  let tree = parse_expr("1 + 2 == 3");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (BinaryExpr
            (NumberLit
              " "
              "1")
            " "
            "+"
            (NumberLit
              " "
              "2"))
          " "
          "=="
          (NumberLit
            " "
            "3")))"#]]
  .assert_eq(&tree);
}
