use super::parse_body;

/* basic tables */

// Simple table produces MdTable with header, separator, and data rows
#[test]
fn parse_body_should_produce_table_for_pipe_delimited_rows() {
  let tree = parse_body(
    r#"| a | b |
| --- | --- |
| 1 | 2 |
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

// Table with bold in header cell produces MdBold inside MdTableCell
#[test]
fn parse_body_should_produce_bold_node_inside_table_header_cell() {
  let tree = parse_body(
    r#"| **h** |
| --- |
| cell |
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

// Table with links in cells produces MdLink nodes inside MdTableCell
#[test]
fn parse_body_should_produce_link_nodes_inside_table_cells() {
  let tree = parse_body(
    r#"| [a](x) | [b](y) |
| --- | --- |
| 1 | 2 |
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

/* indented tables */

// Indented table rows produce MdTable with leading space tokens
#[test]
fn parse_body_should_produce_table_for_indented_rows() {
  let tree = parse_body(
    r#"  | a | b |
    | --- | --- |
  | 1 | 2 |
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

// Paragraph followed by indented table produces both nodes
#[test]
fn parse_body_should_produce_paragraph_then_indented_table() {
  let tree = parse_body(
    r#"hello world
  | a | b |
  | --- | --- |
  | 1 | 2 |
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

// Indented table followed by paragraph produces both nodes
#[test]
fn parse_body_should_produce_indented_table_then_paragraph() {
  let tree = parse_body(
    r#"  | a | b |
  | --- | --- |
  | 1 | 2 |
hello world
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

// Table with mixed row indentation uses per-row leading spaces
#[test]
fn parse_body_should_produce_table_with_mixed_indentation() {
  let tree = parse_body(
    r#"| a | b |
    | --- | --- |
  | 1 | 2 |
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

/* tables in containers */

// Indented table inside list item produces MdTable nested in MdBulletListItem
#[test]
fn parse_body_should_produce_table_nested_in_list_item() {
  let tree = parse_body(
    r#"- item

  | a | b |
  | --- | --- |
  | 1 | 2 |
- item2
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

// Table inside blockquote produces MdTable nested in MdBlockquote
#[test]
fn parse_body_should_produce_table_nested_in_blockquote() {
  let tree = parse_body(
    r#"> | a | b |
> | --- | --- |
> | 1 | 2 |
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}

// Table in list item with continuation paragraph after blank line
#[test]
fn parse_body_should_produce_table_in_list_item_with_continuation_paragraph() {
  let tree = parse_body(
    r#"- parent

  | a | b |
  | --- | --- |
  | 1 | 2 |

  continued
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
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
    "\n"))"#
  );
}
