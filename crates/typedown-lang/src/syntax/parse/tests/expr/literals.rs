use super::parse_expr;

/* numeric literals */

// Integer literal produces NumberLit node
#[test]
fn parse_expr_should_produce_number_lit_for_integer() {
  let tree = parse_expr("1");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (NumberLit
    " "
    "1"))"#
  );
}

// Decimal literal produces NumberLit node
#[test]
fn parse_expr_should_produce_number_lit_for_decimal() {
  let tree = parse_expr("3.14");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (NumberLit
    " "
    "3.14"))"#
  );
}

/* string literals */

// Double-quoted string produces StringLit node
#[test]
fn parse_expr_should_produce_string_lit_for_double_quoted_string() {
  let tree = parse_expr(r#""hello""#);
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (StringLit
    " "
    "\""
    "hello"
    "\""))"#
  );
}

// Single-quoted string produces StringLit node
#[test]
fn parse_expr_should_produce_string_lit_for_single_quoted_string() {
  let tree = parse_expr("'hello'");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (StringLit
    " "
    "'"
    "hello"
    "'"))"#
  );
}

/* identifier literals */

// Identifier produces IdentLit node
#[test]
fn parse_expr_should_produce_ident_lit_for_bare_identifier() {
  let tree = parse_expr("true");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (IdentLit
    " "
    "true"))"#
  );
}

/* list literals */

// List literal `[1, 2]` produces ListLit node
#[test]
fn parse_expr_should_produce_list_lit_for_list_expression() {
  let tree = parse_expr("[1, 2]");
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
        "2"))
    "]"))"#
  );
}

// Empty list `[]` produces ListLit with no items
#[test]
fn parse_expr_should_produce_empty_list_lit_for_empty_brackets() {
  let tree = parse_expr("[]");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (ListLit
    " "
    "["
    "]"))"#
  );
}

// Nested list `[[1], [2]]` produces nested ListLit nodes
#[test]
fn parse_expr_should_produce_nested_list_lits_for_nested_list() {
  let tree = parse_expr("[[1], [2]]");
  assert_eq!(
    tree,
    r#"(YamlMappingEntryValue
  (ListLit
    " "
    "["
    (ListItem
      (ListLit
        "["
        (ListItem
          (NumberLit
            "1"))
        "]"))
    ","
    (ListItem
      (ListLit
        " "
        "["
        (ListItem
          (NumberLit
            "2"))
        "]"))
    "]"))"#
  );
}

/* dictionary literals */

// Dictionary literal `{a: 1}` produces DictLit node
#[test]
fn parse_expr_should_produce_dict_lit_for_dict_expression() {
  let tree = parse_expr("{a: 1}");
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
          "1")))
    "}"))"#
  );
}
