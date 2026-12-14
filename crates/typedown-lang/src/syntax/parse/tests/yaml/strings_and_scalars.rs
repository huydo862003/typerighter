use super::{parse_frontmatter, parse_frontmatter_with_diagnostics};
use crate::syntax::diagnostic::*;
use crate::tests::utils::parse::*;

/* string literals */

// Double-quoted string value produces StringLit node
#[test]
fn parse_frontmatter_should_produce_string_lit_for_double_quoted_value() {
  let tree = parse_frontmatter(r#"title: "hello""#);
  assert_eq!(
    tree,
    r#"(YamlFrontmatter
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
  "\n")"#
  );
}

// Double single-quote escape inside single-quoted string emits diagnostic
#[test]
fn parse_frontmatter_should_emit_diagnostic_for_double_single_quote_escape() {
  let (_tree, diagnostics) = parse_frontmatter_with_diagnostics("title: 'What''s'");
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic.kind, TdDiagnosticKind::UnexpectedToken)),
    "expected UnexpectedToken diagnostic, got {diagnostics:?}"
  );
}

// Folded block string in a sequence produces YamlFoldedBlockStrLit
#[test]
fn parse_frontmatter_should_produce_folded_block_str_lit_in_sequence() {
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

/* block strings in sequences */

// Sequence items with folded block strings parse without error nodes
#[test]
fn parse_frontmatter_should_support_folded_block_string_in_sequence() {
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

// Sequence items with literal block strings parse without error nodes
#[test]
fn parse_frontmatter_should_support_literal_block_string_in_sequence() {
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

/* block strings in mappings */

// Mapping with folded block string value parses without error nodes
#[test]
fn parse_frontmatter_should_support_folded_block_string_as_mapping_value() {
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

// Mapping with literal block string value parses without error nodes
#[test]
fn parse_frontmatter_should_support_literal_block_string_as_mapping_value() {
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

/* block string diagnostics */

// Literal block string with insufficient indent emits InsufficientBlockIndent
#[test]
fn parse_frontmatter_should_emit_insufficient_block_indent_for_literal_block_string() {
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
fn parse_frontmatter_should_emit_insufficient_block_indent_for_folded_block_string() {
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
fn parse_frontmatter_should_emit_diagnostic_for_unquoted_multiword_value() {
  let (_, diagnostics) = parse_frontmatter_with_diagnostics("title: hello world");
  assert!(
    !diagnostics.is_empty(),
    "unquoted multi-word value should produce parse errors, got none"
  );
}
