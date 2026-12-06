use super::parse_expr;
use expect_test::expect;

#[test]
fn parse_number_literal() {
  let tree = parse_expr("1");
  expect![[r#"
      (YamlMappingEntryValue
        (NumberLit
          " "
          "1"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_decimal_literal() {
  let tree = parse_expr("3.14");
  expect![[r#"
      (YamlMappingEntryValue
        (NumberLit
          " "
          "3.14"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_double_quoted_string() {
  let tree = parse_expr(r#""hello""#);
  expect![[r#"
      (YamlMappingEntryValue
        (StringLit
          " "
          "\""
          "hello"
          "\""))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_single_quoted_string() {
  let tree = parse_expr("'hello'");
  expect![[r#"
      (YamlMappingEntryValue
        (StringLit
          " "
          "'"
          "hello"
          "'"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_identifier_literal() {
  let tree = parse_expr("true");
  expect![[r#"
      (YamlMappingEntryValue
        (IdentLit
          " "
          "true"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_list_literal() {
  let tree = parse_expr("[1, 2]");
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
              "2"))
          "]"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_empty_list_literal() {
  let tree = parse_expr("[]");
  expect![[r#"
      (YamlMappingEntryValue
        (ListLit
          " "
          "["
          "]"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_nested_list_literal() {
  let tree = parse_expr("[[1], [2]]");
  expect![[r#"
      (YamlMappingEntryValue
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
          "]"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_dictionary_literal() {
  let tree = parse_expr("{a: 1}");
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
                "1")))
          "}"))"#]]
  .assert_eq(&tree);
}
