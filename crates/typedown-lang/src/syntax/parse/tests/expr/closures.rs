use super::super::helpers::*;
use super::parse_expr;
use crate::syntax::ast::{AstNode, ClosureExpr, SourceFile};
use crate::syntax::red::RedNode;
use expect_test::expect;
use typedown_types::either::Either;

#[test]
fn parse_nullary_closure() {
  let tree = parse_expr("-> today()");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          " "
          "->"
          (CallExpr
            (IdentLit
              " "
              "today")
            "("
            ")")))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_closure_with_params() {
  let tree = parse_expr("(self) -> self.title");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          (ParamListExpr
            " "
            "("
            (IdentLit
              "self")
            ")")
          " "
          "->"
          (BinaryExpr
            (IdentLit
              " "
              "self")
            "."
            (IdentLit
              "title"))))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_closure_with_method_call() {
  let tree = parse_expr("(self) -> self.title.slugify()");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          (ParamListExpr
            " "
            "("
            (IdentLit
              "self")
            ")")
          " "
          "->"
          (CallExpr
            (BinaryExpr
              (BinaryExpr
                (IdentLit
                  " "
                  "self")
                "."
                (IdentLit
                  "title"))
              "."
              (IdentLit
                "slugify"))
            "("
            ")")))"#]]
  .assert_eq(&tree);
}

// Nullary closure with simple identifier body
#[test]
fn parse_nullary_closure_ident() {
  let tree = parse_expr("-> null");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          " "
          "->"
          (IdentLit
            " "
            "null")))"#]]
  .assert_eq(&tree);
}

// Closure body captures the full expression
#[test]
fn parse_nullary_closure_with_binary_body() {
  let tree = parse_expr("-> 1 + 2");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          " "
          "->"
          (BinaryExpr
            (NumberLit
              " "
              "1")
            " "
            "+"
            (NumberLit
              " "
              "2"))))"#]]
  .assert_eq(&tree);
}

// Closure with postfix ? in body
#[test]
fn parse_closure_with_postfix() {
  let tree = parse_expr("(self) -> self.name?");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          (ParamListExpr
            " "
            "("
            (IdentLit
              "self")
            ")")
          " "
          "->"
          (PostfixExpr
            (BinaryExpr
              (IdentLit
                " "
                "self")
              "."
              (IdentLit
                "name"))
            "?")))"#]]
  .assert_eq(&tree);
}

// Empty param list closure
#[test]
fn parse_empty_param_list_closure() {
  let tree = parse_expr("() -> today()");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          (ParamListExpr
            " "
            "("
            ")")
          " "
          "->"
          (CallExpr
            (IdentLit
              " "
              "today")
            "("
            ")")))"#]]
  .assert_eq(&tree);
}

// Multi-param closure
#[test]
fn parse_multi_param_closure() {
  let tree = parse_expr("(a, b) -> a + b");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          (ParamListExpr
            " "
            "("
            (IdentLit
              "a")
            ","
            (IdentLit
              " "
              "b")
            ")")
          " "
          "->"
          (BinaryExpr
            (IdentLit
              " "
              "a")
            " "
            "+"
            (IdentLit
              " "
              "b"))))"#]]
  .assert_eq(&tree);
}

// Nested closure
#[test]
fn parse_nested_closure() {
  let tree = parse_expr("-> -> 1");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          " "
          "->"
          (ClosureExpr
            " "
            "->"
            (NumberLit
              " "
              "1"))))"#]]
  .assert_eq(&tree);
}

// Closure as right operand of binary expression
#[test]
fn parse_closure_as_rhs() {
  let tree = parse_expr("a + -> b");
  expect![[r#"
      (YamlMappingEntryValue
        (BinaryExpr
          (IdentLit
            " "
            "a")
          " "
          "+"
          (ClosureExpr
            " "
            "->"
            (IdentLit
              " "
              "b"))))"#]]
  .assert_eq(&tree);
}

// Positive test: bare identifier as closure param with full tree assertion
#[test]
fn parse_closure_bare_ident_param() {
  let tree = parse_expr("x -> x + 1");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          (IdentLit
            " "
            "x")
          " "
          "->"
          (BinaryExpr
            (IdentLit
              " "
              "x")
            " "
            "+"
            (NumberLit
              " "
              "1"))))"#]]
  .assert_eq(&tree);
}

// Positive test: param list with trailing comma with full tree assertion
#[test]
fn parse_closure_trailing_comma_params() {
  let tree = parse_expr("(a, b,) -> a * b");
  expect![[r#"
      (YamlMappingEntryValue
        (ClosureExpr
          (ParamListExpr
            " "
            "("
            (IdentLit
              "a")
            ","
            (IdentLit
              " "
              "b")
            ","
            ")")
          " "
          "->"
          (BinaryExpr
            (IdentLit
              " "
              "a")
            " "
            "*"
            (IdentLit
              " "
              "b"))))"#]]
  .assert_eq(&tree);
}

// AST node tests for ClosureExpr and ParamListExpr
#[test]
fn ast_closure_expr_and_param_list() {
  let (root_syntax, _) = parse(
    r#"---
key: (a, b) -> a + b
---
"#,
  );
  let root_red = RedNode::new_root(root_syntax.as_node().unwrap().clone());
  let source = SourceFile::cast(root_red).unwrap();
  let expr = source
    .frontmatter()
    .unwrap()
    .mapping()
    .unwrap()
    .values()
    .next()
    .unwrap();

  let closure = ClosureExpr::cast(expr.syntax().clone()).expect("expected ClosureExpr");

  // Test params() returning Either::Left(ParamListExpr)
  match closure.params() {
    Some(Either::Left(param_list)) => {
      let params: Vec<String> = param_list.params().filter_map(|id| id.value()).collect();
      assert_eq!(params, vec!["a", "b"]);
    }
    _ => panic!("expected ParamListExpr in closure params"),
  }

  // Test body() returning Expr
  assert!(closure.body().is_some());

  // Test single bare ident parameter closure
  let (root_syntax2, _) = parse(
    r#"---
key: x -> x + 1
---
"#,
  );
  let root_red2 = RedNode::new_root(root_syntax2.as_node().unwrap().clone());
  let source2 = SourceFile::cast(root_red2).unwrap();
  let expr2 = source2
    .frontmatter()
    .unwrap()
    .mapping()
    .unwrap()
    .values()
    .next()
    .unwrap();

  let closure2 =
    ClosureExpr::cast(expr2.syntax().clone()).expect("expected ClosureExpr for bare ident");

  match closure2.params() {
    Some(Either::Right(ident)) => {
      assert_eq!(ident.value().as_deref(), Some("x"));
    }
    _ => panic!("expected IdentLit in closure params"),
  }
}
