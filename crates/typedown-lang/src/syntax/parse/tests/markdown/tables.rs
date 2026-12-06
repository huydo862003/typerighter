use super::parse_body;
use expect_test::expect;

// Parses a table
#[test]
fn parse_table_simple() {
  let tree = parse_body(
    r#"| a | b |
| --- | --- |
| 1 | 2 |
"#,
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody
          (MdTable
            (MdTableHeaderRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "a"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "b"
                  " "))
              "|")
            "\n"
            (MdTableSeparatorRow
              "|"
              " "
              "---"
              " "
              "|"
              " "
              "---"
              " "
              "|")
            "\n"
            (MdTableDataRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "1"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "2"
                  " "))
              "|"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses bold in table cells
#[test]
fn parse_table_with_bold_cells() {
  let tree = parse_body(
    r#"| **h** |
| --- |
| cell |
"#,
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody
          (MdTable
            (MdTableHeaderRow
              "|"
              (MdTableCell
                " "
                (MdBold
                  "**"
                  (MdText
                    "h")
                  "**")
                (MdText
                  " "))
              "|")
            "\n"
            (MdTableSeparatorRow
              "|"
              " "
              "---"
              " "
              "|")
            "\n"
            (MdTableDataRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "cell"
                  " "))
              "|"))
          "\n"))"#]]
  .assert_eq(&tree);
}

// Parses links in table cells
#[test]
fn parse_table_with_links() {
  let tree = parse_body(
    r#"| [a](x) | [b](y) |
| --- | --- |
| 1 | 2 |
"#,
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody
          (MdTable
            (MdTableHeaderRow
              "|"
              (MdTableCell
                " "
                (MdLink
                  "["
                  (MdText
                    "a")
                  "]"
                  "("
                  (MdText
                    "x")
                  ")")
                (MdText
                  " "))
              "|"
              (MdTableCell
                " "
                (MdLink
                  "["
                  (MdText
                    "b")
                  "]"
                  "("
                  (MdText
                    "y")
                  ")")
                (MdText
                  " "))
              "|")
            "\n"
            (MdTableSeparatorRow
              "|"
              " "
              "---"
              " "
              "|"
              " "
              "---"
              " "
              "|")
            "\n"
            (MdTableDataRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "1"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "2"
                  " "))
              "|"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_table_indented_rows() {
  let tree = parse_body(
    r#"  | a | b |
    | --- | --- |
  | 1 | 2 |
"#,
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody
          (MdTable
            " "
            " "
            (MdTableHeaderRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "a"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "b"
                  " "))
              "|")
            "\n"
            " "
            " "
            " "
            " "
            (MdTableSeparatorRow
              "|"
              " "
              "---"
              " "
              "|"
              " "
              "---"
              " "
              "|")
            "\n"
            " "
            " "
            (MdTableDataRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "1"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "2"
                  " "))
              "|"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_paragraph_then_indented_table() {
  let tree = parse_body(
    r#"hello world
  | a | b |
  | --- | --- |
  | 1 | 2 |
"#,
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody
          (MdParagraph
            (MdText
              "hello"
              " "
              "world"))
          "\n"
          (MdTable
            " "
            " "
            (MdTableHeaderRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "a"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "b"
                  " "))
              "|")
            "\n"
            " "
            " "
            (MdTableSeparatorRow
              "|"
              " "
              "---"
              " "
              "|"
              " "
              "---"
              " "
              "|")
            "\n"
            " "
            " "
            (MdTableDataRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "1"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "2"
                  " "))
              "|"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_indented_table_then_paragraph() {
  let tree = parse_body(
    r#"  | a | b |
  | --- | --- |
  | 1 | 2 |
hello world
"#,
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody
          (MdTable
            " "
            " "
            (MdTableHeaderRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "a"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "b"
                  " "))
              "|")
            "\n"
            " "
            " "
            (MdTableSeparatorRow
              "|"
              " "
              "---"
              " "
              "|"
              " "
              "---"
              " "
              "|")
            "\n"
            " "
            " "
            (MdTableDataRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "1"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "2"
                  " "))
              "|"))
          "\n"
          (MdParagraph
            (MdText
              "hello"
              " "
              "world"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_table_mixed_indentation() {
  let tree = parse_body(
    r#"| a | b |
    | --- | --- |
  | 1 | 2 |
"#,
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody
          (MdTable
            (MdTableHeaderRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "a"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "b"
                  " "))
              "|")
            "\n"
            " "
            " "
            " "
            " "
            (MdTableSeparatorRow
              "|"
              " "
              "---"
              " "
              "|"
              " "
              "---"
              " "
              "|")
            "\n"
            " "
            " "
            (MdTableDataRow
              "|"
              (MdTableCell
                " "
                (MdText
                  "1"
                  " "))
              "|"
              (MdTableCell
                " "
                (MdText
                  "2"
                  " "))
              "|"))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_indented_table_in_list() {
  let tree = parse_body(
    r#"- item

  | a | b |
  | --- | --- |
  | 1 | 2 |
- item2
"#,
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody
          (MdBulletList
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "item"))
              "\n"
              "\n"
              (MdPrefix
                " "
                " ")
              (MdTable
                (MdTableHeaderRow
                  "|"
                  (MdTableCell
                    " "
                    (MdText
                      "a"
                      " "))
                  "|"
                  (MdTableCell
                    " "
                    (MdText
                      "b"
                      " "))
                  "|")
                "\n"
                (MdPrefix
                  " "
                  " ")
                (MdTableSeparatorRow
                  "|"
                  " "
                  "---"
                  " "
                  "|"
                  " "
                  "---"
                  " "
                  "|")
                "\n"
                (MdPrefix
                  " "
                  " ")
                (MdTableDataRow
                  "|"
                  (MdTableCell
                    " "
                    (MdText
                      "1"
                      " "))
                  "|"
                  (MdTableCell
                    " "
                    (MdText
                      "2"
                      " "))
                  "|")))
            "\n"
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "item"
                  "2"))))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_indented_table_in_blockquote() {
  let tree = parse_body(
    r#"> | a | b |
> | --- | --- |
> | 1 | 2 |
"#,
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody
          (MdBlockquote
            ">"
            " "
            (MdTable
              (MdTableHeaderRow
                "|"
                (MdTableCell
                  " "
                  (MdText
                    "a"
                    " "))
                "|"
                (MdTableCell
                  " "
                  (MdText
                    "b"
                    " "))
                "|")
              "\n"
              (MdPrefix
                ">"
                " ")
              (MdTableSeparatorRow
                "|"
                " "
                "---"
                " "
                "|"
                " "
                "---"
                " "
                "|")
              "\n"
              (MdPrefix
                ">"
                " ")
              (MdTableDataRow
                "|"
                (MdTableCell
                  " "
                  (MdText
                    "1"
                    " "))
                "|"
                (MdTableCell
                  " "
                  (MdText
                    "2"
                    " "))
                "|")))
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_indented_table_in_list_with_continuation() {
  let tree = parse_body(
    r#"- parent

  | a | b |
  | --- | --- |
  | 1 | 2 |

  continued
"#,
  );
  expect![[r#"
      (SourceFile
        (YamlFrontmatter
          ""
          "---"
          "\n"
          ""
          "---"
          "\n")
        (MdBody
          (MdBulletList
            (MdBulletListItem
              "-"
              " "
              (MdParagraph
                (MdText
                  "parent"))
              "\n"
              "\n"
              (MdPrefix
                " "
                " ")
              (MdTable
                (MdTableHeaderRow
                  "|"
                  (MdTableCell
                    " "
                    (MdText
                      "a"
                      " "))
                  "|"
                  (MdTableCell
                    " "
                    (MdText
                      "b"
                      " "))
                  "|")
                "\n"
                (MdPrefix
                  " "
                  " ")
                (MdTableSeparatorRow
                  "|"
                  " "
                  "---"
                  " "
                  "|"
                  " "
                  "---"
                  " "
                  "|")
                "\n"
                (MdPrefix
                  " "
                  " ")
                (MdTableDataRow
                  "|"
                  (MdTableCell
                    " "
                    (MdText
                      "1"
                      " "))
                  "|"
                  (MdTableCell
                    " "
                    (MdText
                      "2"
                      " "))
                  "|"))
              "\n"
              "\n"
              (MdPrefix
                " "
                " ")
              (MdParagraph
                (MdText
                  "continued"))))
          "\n"))"#]]
  .assert_eq(&tree);
}
