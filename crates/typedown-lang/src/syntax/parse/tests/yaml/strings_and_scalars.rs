use super::super::helpers::*;
use super::{parse_frontmatter, parse_frontmatter_with_diagnostics};
use crate::syntax::diagnostic::*;
use expect_test::expect;

// Strings
#[test]
fn string_value() {
  let tree = parse_frontmatter(r#"title: "hello""#);
  expect![[r#"
      (YamlFrontmatter
        ""
        "---"
        "\n"
        (YamlMapping
          ""
          (YamlMappingEntry
            (YamlMappingEntryKey
              "title")
            ":"
            (YamlMappingEntryValue
              (StringLit
                " "
                "\""
                "hello"
                "\"")))
          "\n"
          "")
        "---"
        "\n")"#]]
  .assert_eq(&tree);
}

#[test]
fn yaml_double_single_quote_escape_emits_diagnostic() {
  let (_tree, diagnostics) = parse_frontmatter_with_diagnostics("title: 'What''s'");
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic.kind, TdDiagnosticKind::UnexpectedToken)),
    "expected UnexpectedToken diagnostic, got {diagnostics:?}"
  );
}

#[test]
fn block_string_in_sequence() {
  let tree = parse_frontmatter(
    r#"items:
  - >
    hello
    world
  - >
    foo"#,
  );
  assert!(tree.contains("YamlFoldedBlockStrLit"));
}

// Sequence items with folded block strings
#[test]
fn seq_with_folded_block_string() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"key:
  - >
    hello
    world
  - value2"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(tree.contains("YamlFoldedBlockStrLit"));
  assert!(!tree.contains("Error"));
}

// Sequence items with literal block strings
#[test]
fn seq_with_literal_block_string() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"key:
  - |
    line1
    line2
  - other"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(tree.contains("YamlLiteralBlockStrLit"));
  assert!(!tree.contains("Error"));
}

// Mapping with folded block string value
#[test]
fn mapping_with_folded_block_string() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"desc: >
  this is
  folded
title: hello"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(tree.contains("YamlFoldedBlockStrLit"));
  assert!(!tree.contains("Error"));
}

// Mapping with literal block string value
#[test]
fn mapping_with_literal_block_string() {
  let full = format!(
    r#"---
{}
---
"#,
    r#"desc: |
  line one
  line two
title: hello"#
  );
  let (ast, _) = parse(&full);
  let tree = render_tree(&ast);
  assert!(tree.contains("YamlLiteralBlockStrLit"));
  assert!(!tree.contains("Error"));
}

// Literal block string with insufficient indent emits InsufficientBlockIndent
#[test]
fn literal_block_string_insufficient_indent() {
  let (_, diagnostics) = parse_frontmatter_with_diagnostics(
    r#"outer:
  desc: |
  line one
"#,
  );
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::InsufficientBlockIndent { .. },
      ..
    }
  )));
}

// Folded block string with insufficient indent emits InsufficientBlockIndent
#[test]
fn folded_block_str_insufficient_indent() {
  let (_, diagnostics) = parse_frontmatter_with_diagnostics(
    r#"outer:
  desc: >
  line one
"#,
  );
  assert!(diagnostics.iter().any(|diagnostic| matches!(
    diagnostic,
    TdDiagnostic {
      kind: TdDiagnosticKind::InsufficientBlockIndent { .. },
      ..
    }
  )));
}

// Unquoted multi-word value should produce a parse error
#[test]
fn unquoted_multiword_value_has_parse_error() {
  let (_, diagnostics) = parse_frontmatter_with_diagnostics("title: hello world");
  assert!(
    !diagnostics.is_empty(),
    "unquoted multi-word value should produce parse errors, got none"
  );
}
