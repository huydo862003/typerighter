use super::parse_expr;

/* binary operators */

// Addition produces BinaryExpr node
#[test]
fn parse_expr_should_produce_binary_expr_for_addition() {
  let tree = parse_expr("1 + 2");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (BinaryExpr
    (NumberLit
      " "
      "1")
    " "
    "+"
    (NumberLit
      " "
      "2")))"#
  );
}

// Parenthesized expression produces ParenExpr node
#[test]
fn parse_expr_should_produce_paren_expr_for_parenthesized_expression() {
  let tree = parse_expr("(1)");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (ParenExpr
    " "
    "("
    (NumberLit
      "1")
    ")"))"#
  );
}

// Subtraction produces BinaryExpr node
#[test]
fn parse_expr_should_produce_binary_expr_for_subtraction() {
  let tree = parse_expr("3 - 1");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (BinaryExpr
    (NumberLit
      " "
      "3")
    " "
    "-"
    (NumberLit
      " "
      "1")))"#
  );
}

// Multiplication produces BinaryExpr node
#[test]
fn parse_expr_should_produce_binary_expr_for_multiplication() {
  let tree = parse_expr("2 * 3");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (BinaryExpr
    (NumberLit
      " "
      "2")
    " "
    "*"
    (NumberLit
      " "
      "3")))"#
  );
}

// Division produces BinaryExpr node
#[test]
fn parse_expr_should_produce_binary_expr_for_division() {
  let tree = parse_expr("6 / 2");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (BinaryExpr
    (NumberLit
      " "
      "6")
    " "
    "/"
    (NumberLit
      " "
      "2")))"#
  );
}

/* prefix operators */

// Unary negation produces PrefixExpr node
#[test]
fn parse_expr_should_produce_prefix_expr_for_unary_negation() {
  let tree = parse_expr("-1");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (PrefixExpr
    " "
    "-"
    (NumberLit
      "1")))"#
  );
}

/* postfix operators */

// Postfix `?` on identifier produces PostfixExpr node
#[test]
fn parse_expr_should_produce_postfix_expr_for_question_mark_on_ident() {
  let tree = parse_expr("string?");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (PostfixExpr
    (IdentLit
      " "
      "string")
    "?"))"#
  );
}

// Postfix `?` on member access produces PostfixExpr wrapping BinaryExpr
#[test]
fn parse_expr_should_produce_postfix_expr_for_question_mark_on_member_access() {
  let tree = parse_expr("a.b?");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (PostfixExpr
    (BinaryExpr
      (IdentLit
        " "
        "a")
      "."
      (IdentLit
        "b"))
    "?"))"#
  );
}

// Postfix `?` on index expression produces PostfixExpr wrapping IndexExpr
#[test]
fn parse_expr_should_produce_postfix_expr_for_question_mark_on_index() {
  let tree = parse_expr("list[string]?");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (PostfixExpr
    (IndexExpr
      (IdentLit
        " "
        "list")
      "["
      (IdentLit
        "string")
      "]")
    "?"))"#
  );
}

/* operator precedence */

// Multiplication binds tighter than addition
#[test]
fn parse_expr_should_give_multiply_higher_precedence_than_add() {
  let tree = parse_expr("1 + 2 * 3");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "3"))))"#
  );
}

// Parentheses override precedence
#[test]
fn parse_expr_should_allow_parens_to_override_precedence() {
  let tree = parse_expr("(1 + 2) * 3");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
      "3")))"#
  );
}

// Complex expression with call and list
#[test]
fn parse_expr_should_produce_correct_tree_for_call_with_binary_and_list_args() {
  let tree = parse_expr("f(1 + 2, [3])");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
    ")"))"#
  );
}

// Addition is left-associative
#[test]
fn parse_expr_should_be_left_associative_for_addition() {
  let tree = parse_expr("1 + 2 + 3");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
      "3")))"#
  );
}

// Subtraction is left-associative
#[test]
fn parse_expr_should_be_left_associative_for_subtraction() {
  let tree = parse_expr("5 - 3 - 1");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
      "1")))"#
  );
}

// Multiplication binds tighter than subtraction
#[test]
fn parse_expr_should_give_multiply_higher_precedence_than_subtract() {
  let tree = parse_expr("5 - 2 * 3");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "3"))))"#
  );
}

// Division binds tighter than addition
#[test]
fn parse_expr_should_give_divide_higher_precedence_than_add() {
  let tree = parse_expr("1 + 6 / 2");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "2"))))"#
  );
}

// Unary minus on left side of binary expression
#[test]
fn parse_expr_should_produce_prefix_expr_as_lhs_of_binary_expr() {
  let tree = parse_expr("-1 + 2");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
      "2")))"#
  );
}

// Unary minus on right side of binary expression
#[test]
fn parse_expr_should_produce_prefix_expr_as_rhs_of_binary_expr() {
  let tree = parse_expr("1 + -2");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
        "2"))))"#
  );
}

// Equality operator produces BinaryExpr
#[test]
fn parse_expr_should_produce_binary_expr_for_equality_operator() {
  let tree = parse_expr("1 == 2");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (BinaryExpr
    (NumberLit
      " "
      "1")
    " "
    "=="
    (NumberLit
      " "
      "2")))"#
  );
}

// Logical AND operator produces BinaryExpr
#[test]
fn parse_expr_should_produce_binary_expr_for_logical_and() {
  let tree = parse_expr("true && false");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (BinaryExpr
    (IdentLit
      " "
      "true")
    " "
    "&&"
    (IdentLit
      " "
      "false")))"#
  );
}

// Arithmetic operators have higher precedence than equality
#[test]
fn parse_expr_should_give_arithmetic_higher_precedence_than_equality() {
  let tree = parse_expr("1 + 2 == 3");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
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
      "3")))"#
  );
}
