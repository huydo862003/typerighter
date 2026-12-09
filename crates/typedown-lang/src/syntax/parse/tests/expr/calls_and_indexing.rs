use super::parse_expr;

/* call expressions */

// Function call with multiple args produces CallExpr node
#[test]
fn parse_expr_should_produce_call_expr_for_function_call() {
  let tree = parse_expr("f(1, 2)");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
    ")"))"#
  );
}

/* index expressions */

// Single-index access produces IndexExpr node
#[test]
fn parse_expr_should_produce_index_expr_for_single_index() {
  let tree = parse_expr("x[0]");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (IndexExpr
    (IdentLit
      " "
      "x")
    "["
    (NumberLit
      "0")
    "]"))"#
  );
}

// Multi-index access produces IndexExpr node with multiple items
#[test]
fn parse_expr_should_produce_index_expr_for_multiple_indices() {
  let tree = parse_expr("x[0, 1]");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
    "]"))"#
  );
}

// Index with expression argument produces IndexExpr wrapping BinaryExpr
#[test]
fn parse_expr_should_produce_index_expr_with_binary_expr_argument() {
  let tree = parse_expr("x[a + 1]");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
    "]"))"#
  );
}

// Chained index access produces nested IndexExpr nodes
#[test]
fn parse_expr_should_produce_nested_index_expr_for_chained_access() {
  let tree = parse_expr("x[0][1]");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
    "]"))"#
  );
}

// Index on call result produces IndexExpr wrapping CallExpr
#[test]
fn parse_expr_should_produce_index_expr_on_call_result() {
  let tree = parse_expr("f(x)[0]");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
    "]"))"#
  );
}
