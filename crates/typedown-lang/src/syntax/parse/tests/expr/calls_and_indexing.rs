use super::parse_expr;
use expect_test::expect;

#[test]
fn parse_call_expression() {
  let tree = parse_expr("f(1, 2)");
  expect![[r#"
      (YamlMappingEntryValue
        (CallExpr
          (IdentLit
            " "
            "f")
          "("
          (NumberLit
            "1")
          ","
          (NumberLit
            " "
            "2")
          ")"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_index_single() {
  let tree = parse_expr("x[0]");
  expect![[r#"
      (YamlMappingEntryValue
        (IndexExpr
          (IdentLit
            " "
            "x")
          "["
          (NumberLit
            "0")
          "]"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_index_multiple() {
  let tree = parse_expr("x[0, 1]");
  expect![[r#"
      (YamlMappingEntryValue
        (IndexExpr
          (IdentLit
            " "
            "x")
          "["
          (NumberLit
            "0")
          ","
          (NumberLit
            " "
            "1")
          "]"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_index_with_expression() {
  let tree = parse_expr("x[a + 1]");
  expect![[r#"
      (YamlMappingEntryValue
        (IndexExpr
          (IdentLit
            " "
            "x")
          "["
          (BinaryExpr
            (IdentLit
              "a")
            " "
            "+"
            (NumberLit
              " "
              "1"))
          "]"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_index_chained() {
  let tree = parse_expr("x[0][1]");
  expect![[r#"
      (YamlMappingEntryValue
        (IndexExpr
          (IndexExpr
            (IdentLit
              " "
              "x")
            "["
            (NumberLit
              "0")
            "]")
          "["
          (NumberLit
            "1")
          "]"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_index_on_call() {
  let tree = parse_expr("f(x)[0]");
  expect![[r#"
      (YamlMappingEntryValue
        (IndexExpr
          (CallExpr
            (IdentLit
              " "
              "f")
            "("
            (IdentLit
              "x")
            ")")
          "["
          (NumberLit
            "0")
          "]"))"#]]
  .assert_eq(&tree);
}
