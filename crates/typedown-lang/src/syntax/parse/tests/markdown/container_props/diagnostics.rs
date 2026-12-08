use super::super::*;

/* prop diagnostic cases */

// Unclosed prop block reports UnclosedContainerPropBlock
#[test]
fn parse_body_should_emit_unclosed_prop_block_diagnostic_for_missing_closing_brace() {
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

// Non-identifier where prop key expected reports UnexpectedContainerPropItem
#[test]
fn parse_body_should_emit_unexpected_prop_item_diagnostic_for_non_identifier_prop_key() {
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

// Prop with = and no value reports MissingContainerPropValueAfterEq
#[test]
fn parse_body_should_emit_missing_prop_value_diagnostic_for_eq_without_value() {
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

/* list prop error recovery */

// Invalid element in list prop synchronizes without crash and emits diagnostic
#[test]
fn parse_body_should_emit_diagnostic_and_produce_list_lit_for_invalid_list_prop_element() {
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

// Invalid element mid-list synchronizes and parses what it can
#[test]
fn parse_body_should_produce_list_lit_and_diagnostic_for_invalid_mid_list_element() {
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

// List terminated early by } closes without crash
#[test]
fn parse_body_should_produce_list_lit_for_list_prop_terminated_by_closing_brace() {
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

// Unterminated list at newline closes gracefully
#[test]
fn parse_body_should_produce_list_lit_for_unterminated_list_prop_at_newline() {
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

/* dict prop error recovery */

// Invalid value in dict entry synchronizes without crash
#[test]
fn parse_body_should_produce_dict_lit_and_diagnostic_for_invalid_dict_prop_value() {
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

// Dict entry missing colon synchronizes without crash
#[test]
fn parse_body_should_produce_dict_lit_for_dict_prop_entry_missing_colon() {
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

// Unterminated dict at newline closes gracefully
#[test]
fn parse_body_should_produce_dict_lit_for_unterminated_dict_prop_at_newline() {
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

// Invalid element in nested list inside dict value recovers without crash
#[test]
fn parse_body_should_produce_dict_lit_and_list_lit_for_invalid_nested_list_inside_dict_prop() {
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
