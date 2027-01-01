use super::parse_expr;
use crate::syntax::ast::{AstNode, ClosureExpr, SourceFile};
use crate::syntax::red::RedNode;
use crate::tests::utils::parse::*;
use typedown_types::either::Either;

/* nullary closures */

// Nullary closure with call body produces ClosureExpr node
#[test]
fn parse_expr_should_produce_closure_expr_for_nullary_closure_with_call() {
  let tree = parse_expr("-> today()");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (ClosureExpr
    " "
    "->"
    (CallExpr
      (IdentLit
        " "
        "today")
      "("
      ")")))"#
  );
}

// Nullary closure with identifier body produces ClosureExpr node
#[test]
fn parse_expr_should_produce_closure_expr_for_nullary_closure_with_ident() {
  let tree = parse_expr("-> null");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (ClosureExpr
    " "
    "->"
    (IdentLit
      " "
      "null")))"#
  );
}

// Nullary closure with binary body produces ClosureExpr with BinaryExpr
#[test]
fn parse_expr_should_produce_closure_expr_for_nullary_closure_with_binary_body() {
  let tree = parse_expr("-> 1 + 2");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "2"))))"#
  );
}

/* param list closures */

// Closure with single param produces ClosureExpr with ParamListExpr
#[test]
fn parse_expr_should_produce_closure_expr_with_single_param_list() {
  let tree = parse_expr("(self) -> self.title");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "title"))))"#
  );
}

// Closure with method call in body produces nested CallExpr and BinaryExpr
#[test]
fn parse_expr_should_produce_closure_expr_with_method_call_body() {
  let tree = parse_expr("(self) -> self.title.slugify()");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
      ")")))"#
  );
}

// Closure with postfix ? in body produces PostfixExpr inside ClosureExpr
#[test]
fn parse_expr_should_produce_closure_expr_with_postfix_in_body() {
  let tree = parse_expr("(self) -> self.name?");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
      "?")))"#
  );
}

// Empty param list closure produces ClosureExpr with empty ParamListExpr
#[test]
fn parse_expr_should_produce_closure_expr_with_empty_param_list() {
  let tree = parse_expr("() -> today()");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
      ")")))"#
  );
}

// Multi-param closure produces ClosureExpr with multiple IdentLit params
#[test]
fn parse_expr_should_produce_closure_expr_with_multiple_params() {
  let tree = parse_expr("(a, b) -> a + b");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "b"))))"#
  );
}

// Param list with trailing comma produces ClosureExpr with trailing comma in params
#[test]
fn parse_expr_should_produce_closure_expr_with_trailing_comma_params() {
  let tree = parse_expr("(a, b,) -> a * b");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "b"))))"#
  );
}

/* bare identifier param closures */

// Bare identifier as closure param produces ClosureExpr with IdentLit param
#[test]
fn parse_expr_should_produce_closure_expr_with_bare_ident_param() {
  let tree = parse_expr("x -> x + 1");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "1"))))"#
  );
}

/* nested and compound closures */

// Nested closure produces ClosureExpr containing ClosureExpr
#[test]
fn parse_expr_should_produce_nested_closure_expr() {
  let tree = parse_expr("-> -> 1");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (ClosureExpr
    " "
    "->"
    (ClosureExpr
      " "
      "->"
      (NumberLit
        " "
        "1"))))"#
  );
}

// Closure as right operand of binary expression produces BinaryExpr with ClosureExpr rhs
#[test]
fn parse_expr_should_produce_closure_expr_as_rhs_of_binary_expr() {
  let tree = parse_expr("a + -> b");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "b"))))"#
  );
}

/* AST node tests */

// ClosureExpr and ParamListExpr AST nodes expose correct params and body
#[test]
fn parse_expr_should_expose_correct_ast_nodes_for_closure_with_param_list_and_bare_ident() {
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
      let params: Vec<String> = param_list
        .params()
        .filter_map(|id| id.value().map(|value| value.as_str().to_string()))
        .collect();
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
      assert_eq!(
        ident.value().as_ref().map(|value| value.as_str()),
        Some("x")
      );
    }
    _ => panic!("expected IdentLit in closure params"),
  }
}
