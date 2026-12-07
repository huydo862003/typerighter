use super::{parse_body, parse_body_with_diagnostics};
use crate::syntax::diagnostic::*;
use expect_test::expect;

#[test]
fn parse_container_block_with_number_props() {
  let tree = parse_body(
    r#"::: grid {cols=2 rows=10}
content
:::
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
          (MdContainerBlock
            ":::"
            " "
            "grid"
            (MdContainerPropBlock
              " "
              "{"
              (MdContainerPropItem
                "cols"
                "="
                (NumberLit
                  "2"))
              " "
              (MdContainerPropItem
                "rows"
                "="
                (NumberLit
                  "10"))
              "}")
            "\n"
            (MdContainerSlot
              (MdParagraph
                (MdText
                  "content")))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

// A well-formed numeric prop should not produce diagnostics
#[test]
fn parse_container_block_with_number_prop_no_diagnostics() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: grid {cols=2}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

#[test]
fn parse_container_block_with_decimal_number_prop() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: grid {ratio=2.5}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "decimal prop values should parse without diagnostics, got: {diagnostics:?}"
  );
}

#[test]
fn parse_container_block_with_negative_number_prop() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: grid {offset=-1}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "negative prop values should parse without diagnostics, got: {diagnostics:?}"
  );
}

#[test]
fn parse_container_block_with_bare_boolean_prop() {
  let tree = parse_body(
    r#"::: card {collapsed bordered}
content
:::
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
          (MdContainerBlock
            ":::"
            " "
            "card"
            (MdContainerPropBlock
              " "
              "{"
              (MdContainerPropItem
                "collapsed")
              " "
              (MdContainerPropItem
                "bordered")
              "}")
            "\n"
            (MdContainerSlot
              (MdParagraph
                (MdText
                  "content")))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_container_block_with_bare_boolean_prop_no_diagnostics() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: card {collapsed}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

#[test]
fn parse_container_block_with_props_only() {
  let tree = parse_body(
    r#"::: card {title="Hello" variant="wide"}
content
:::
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
          (MdContainerBlock
            ":::"
            " "
            "card"
            (MdContainerPropBlock
              " "
              "{"
              (MdContainerPropItem
                "title"
                "="
                (StringLit
                  "\""
                  "Hello"
                  "\""))
              " "
              (MdContainerPropItem
                "variant"
                "="
                (StringLit
                  "\""
                  "wide"
                  "\""))
              "}")
            "\n"
            (MdContainerSlot
              (MdParagraph
                (MdText
                  "content")))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

// Same, with a prop block between the label and the first separator
#[test]
fn parse_container_block_with_props_and_leading_slot_separator_no_diagnostics() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: tabs {variant="pill"}
=== one
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "a container with props may start with a slot separator, got: {diagnostics:?}"
  );
}

// A valueless prop (`key` with no `=`) is allowed
#[test]
fn parse_container_block_with_valueless_prop() {
  let tree = parse_body(
    r#"::: card {collapsed}
content
:::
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
          (MdContainerBlock
            ":::"
            " "
            "card"
            (MdContainerPropBlock
              " "
              "{"
              (MdContainerPropItem
                "collapsed")
              "}")
            "\n"
            (MdContainerSlot
              (MdParagraph
                (MdText
                  "content")))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

// A well-formed prop block should not produce diagnostics
#[test]
fn parse_container_block_with_props_no_diagnostics() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: card {title="Hello" variant="wide"}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// An unclosed prop block reports UnclosedContainerPropBlock
#[test]
fn parse_container_block_with_unclosed_props() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: card {title="Hello"
content
:::
"#,
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnclosedContainerPropBlock,
        ..
      }
    )),
    "should report UnclosedContainerPropBlock, got: {diagnostics:?}"
  );
}

// A non-identifier where a prop key is expected reports UnexpectedContainerPropItem
#[test]
fn parse_container_block_with_invalid_prop_key() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: card {"title"}
content
:::
"#,
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnexpectedContainerPropItem,
        ..
      }
    )),
    "should report UnexpectedContainerPropItem, got: {diagnostics:?}"
  );
}

// A prop with `=` and no value should report MissingContainerPropValueAfterEq
#[test]
fn parse_container_block_with_missing_prop_value() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: card {title=}
content
:::
"#,
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::MissingContainerPropValueAfterEq,
        ..
      }
    )),
    "should report MissingContainerPropValueAfterEq, got: {diagnostics:?}"
  );
}

// Conatiners with both props and slots
#[test]
fn parse_container_block_with_props_and_slots() {
  let tree = parse_body(
    r#"::: tabs {variant="pill"}
first
=== second
more
:::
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
          (MdContainerBlock
            ":::"
            " "
            "tabs"
            (MdContainerPropBlock
              " "
              "{"
              (MdContainerPropItem
                "variant"
                "="
                (StringLit
                  "\""
                  "pill"
                  "\""))
              "}")
            "\n"
            (MdContainerSlot
              (MdParagraph
                (MdText
                  "first")))
            "\n"
            (MdContainerSlotSeparator
              "==="
              " "
              "second"
              "\n")
            (MdContainerSlot
              (MdParagraph
                (MdText
                  "more")))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_container_shorthand_with_props() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[grid {cols=2}]]]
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
          (MdContainerShorthand
            "["
            "["
            "["
            "grid"
            (MdContainerPropBlock
              " "
              "{"
              (MdContainerPropItem
                "cols"
                "="
                (NumberLit
                  "2"))
              "}")
            "]"
            "]"
            "]")
          "\n"))"#]]
  .assert_eq(&tree);
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Props can appear directly after label with no space: :::td-alert{kind="info"}
#[test]
fn parse_container_block_no_space_with_props() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#":::td-alert{kind="info"}
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    r#"should produce no diagnostics for ':::td-alert{{kind="info"}}', got: {diagnostics:?}"#
  );
}

// Quoted string prop values in [[[]]] shorthand
#[test]
fn parse_container_shorthand_quoted_string_props() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[icon-row {td="document" lucide="file-text"}]]]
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
          (MdContainerShorthand
            "["
            "["
            "["
            "icon"
            "-"
            "row"
            (MdContainerPropBlock
              " "
              "{"
              (MdContainerPropItem
                "td"
                "="
                (StringLit
                  "\""
                  "document"
                  "\""))
              " "
              (MdContainerPropItem
                "lucide"
                "="
                (StringLit
                  "\""
                  "file-text"
                  "\""))
              "}")
            "]"
            "]"
            "]")
          "\n"))"#]]
  .assert_eq(&tree);
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Spaced form with quoted string props: [[[ label {key="value"} ]]]
#[test]
fn parse_container_shorthand_with_spaced_props() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"[[[ icon-row {td="document" lucide="file-text"} ]]]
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
          (MdContainerShorthand
            "["
            "["
            "["
            " "
            "icon"
            "-"
            "row"
            (MdContainerPropBlock
              " "
              "{"
              (MdContainerPropItem
                "td"
                "="
                (StringLit
                  "\""
                  "document"
                  "\""))
              " "
              (MdContainerPropItem
                "lucide"
                "="
                (StringLit
                  "\""
                  "file-text"
                  "\""))
              "}")
            " "
            "]"
            "]"
            "]")
          "\n"))"#]]
  .assert_eq(&tree);
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Invalid token inside a list synchronizes to the next delimiter, no crash
#[test]
fn prop_list_invalid_element_synchronizes() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::card{data=[@bad]}
:::
"#,
  );
  assert!(
    tree.contains("ListLit"),
    "should still emit ListLit node: {tree}"
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::MissingContainerPropValueAfterEq,
        ..
      }
    )),
    "should report MissingContainerPropValueAfterEq, got: {diagnostics:?}"
  );
}

// Error mid-list: synchronizes to next comma/bracket, parses what it can
#[test]
fn prop_list_error_mid_list_synchronizes() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::card{data=[1, @, 3]}
:::
"#,
  );
  assert!(
    tree.contains("ListLit"),
    "should still emit ListLit node: {tree}"
  );
  assert!(
    !diagnostics.is_empty(),
    "should report at least one diagnostic, got: {diagnostics:?}"
  );
}

// List terminated early by `}`: closes the list without crash
#[test]
fn prop_list_terminated_by_rbrace_no_crash() {
  let (tree, _) = parse_body_with_diagnostics(
    r#":::card{data=[1, 2}
:::
"#,
  );
  assert!(
    tree.contains("ListLit"),
    "should still emit ListLit node: {tree}"
  );
}

// Unterminated list at newline: closes gracefully
#[test]
fn prop_list_unterminated_at_newline_no_crash() {
  let (tree, _) = parse_body_with_diagnostics(
    r#":::card{data=[1, 2
:::
"#,
  );
  assert!(
    tree.contains("ListLit"),
    "should still emit ListLit node: {tree}"
  );
}

// Invalid value in a dict entry: synchronizes, no crash
#[test]
fn prop_dict_invalid_value_synchronizes() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::card{config={color: @bad}}
:::
"#,
  );
  assert!(
    tree.contains("DictLit"),
    "should still emit DictLit node: {tree}"
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::MissingContainerPropValueAfterEq,
        ..
      }
    )),
    "should report MissingContainerPropValueAfterEq, got: {diagnostics:?}"
  );
}

// Dict entry missing colon: synchronizes, no crash
#[test]
fn prop_dict_missing_colon_synchronizes() {
  let (tree, _) = parse_body_with_diagnostics(
    r#":::card{config={color "red"}}
:::
"#,
  );
  assert!(
    tree.contains("DictLit"),
    "should still emit DictLit node: {tree}"
  );
}

// Unterminated dict at newline: closes gracefully
#[test]
fn prop_dict_unterminated_at_newline_no_crash() {
  let (tree, _) = parse_body_with_diagnostics(
    r#":::card{config={color: "red"
:::
"#,
  );
  assert!(
    tree.contains("DictLit"),
    "should still emit DictLit node: {tree}"
  );
}

// Error in nested list inside a dict value: recovers without crash
#[test]
fn prop_dict_nested_list_invalid_element_no_crash() {
  let (tree, _) = parse_body_with_diagnostics(
    r#":::card{config={a: [@bad]}}
:::
"#,
  );
  assert!(
    tree.contains("DictLit"),
    "should still emit DictLit node: {tree}"
  );
  assert!(
    tree.contains("ListLit"),
    "should still emit ListLit node: {tree}"
  );
}

// Nested container with props: :::inner{key=val}
#[test]
fn parse_nested_container_with_props_open() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::outer
:::inner{key=1}
content
:::
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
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
          (MdContainerBlock
            ":::"
            "outer"
            "\n"
            (MdContainerSlot
              (MdContainerBlock
                ":::"
                "inner"
                (MdContainerPropBlock
                  "{"
                  (MdContainerPropItem
                    "key"
                    "="
                    (NumberLit
                      "1"))
                  "}")
                "\n"
                (MdContainerSlot
                  (MdParagraph
                    (MdText
                      "content")))
                "\n"
                ":::"))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

// Kebab-case prop key like col-span
#[test]
fn parse_container_kebab_prop_key() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::grid{col-span=2}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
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
          (MdContainerBlock
            ":::"
            "grid"
            (MdContainerPropBlock
              "{"
              (MdContainerPropItem
                "col"
                "-"
                "span"
                "="
                (NumberLit
                  "2"))
              "}")
            "\n"
            (MdContainerSlot
              (MdParagraph
                (MdText
                  "content")))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}

#[test]
fn parse_container_multiple_kebab_props() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#":::grid{col-span=2 row-span=3}
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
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
          (MdContainerBlock
            ":::"
            "grid"
            (MdContainerPropBlock
              "{"
              (MdContainerPropItem
                "col"
                "-"
                "span"
                "="
                (NumberLit
                  "2"))
              " "
              (MdContainerPropItem
                "row"
                "-"
                "span"
                "="
                (NumberLit
                  "3"))
              "}")
            "\n"
            (MdContainerSlot
              (MdParagraph
                (MdText
                  "content")))
            "\n"
            ":::")
          "\n"))"#]]
  .assert_eq(&tree);
}
