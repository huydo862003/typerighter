use typedown_types::istr::IStr;

use crate::db::derived::check_custom_components::validate;
use crate::db::types::{CustomComponentProp, CustomComponentTyp};
use crate::syntax::ast::{AstNode, MdContainerBlock, MdContainerShorthand};
use crate::syntax::diagnostic::*;
use crate::syntax::green::cache::Cache;
use crate::syntax::parse::ctx::{ParseCtx, ParseResult};
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;
use std::cell::RefCell;
use std::rc::Rc;
use typedown_types::string_stream::StringStream;

fn parse_body(input: &str) -> RedNode {
  let full = format!(
    "---
---
{}",
    input
  );
  let stream = StringStream::new(&full);
  let cache = Rc::new(RefCell::new(Cache::new()));
  let ctx = ParseCtx::new(stream, cache);
  let ParseResult { ast, .. } = ctx.parse();
  RedNode::from_green(0, ast)
}

fn find_first(node: &RedNode, kind: SyntaxKind) -> Option<RedNode> {
  if node.kind() == kind {
    return Some(node.clone());
  }
  for child in node.children() {
    if let Some(found) = find_first(&child, kind) {
      return Some(found);
    }
  }
  None
}

fn find_block(root: &RedNode) -> MdContainerBlock {
  let node = find_first(root, SyntaxKind::MdContainerBlock).unwrap();
  MdContainerBlock::cast(node).unwrap()
}

fn find_shorthand(root: &RedNode) -> MdContainerShorthand {
  let node = find_first(root, SyntaxKind::MdContainerShorthand).unwrap();
  MdContainerShorthand::cast(node).unwrap()
}

/* label */

#[test]
fn container_name_simple() {
  let root = parse_body(
    r#"
::: note
:::
"#,
  );
  assert_eq!(find_block(&root).label(), Some(IStr::new("note")));
}

#[test]
fn container_name_kebab() {
  let root = parse_body(
    r#"
::: td-alert
:::
"#,
  );
  assert_eq!(find_block(&root).label(), Some(IStr::new("td-alert")));
}

#[test]
fn container_name_no_space() {
  let root = parse_body(
    r#"
:::td-alert
:::
"#,
  );
  assert_eq!(find_block(&root).label(), Some(IStr::new("td-alert")));
}

#[test]
fn shorthand_name_kebab() {
  let root = parse_body(
    r#"
[[[directory-index]]]
"#,
  );
  assert_eq!(
    find_shorthand(&root).label(),
    Some(IStr::new("directory-index"))
  );
}

/* prop_names */

#[test]
fn prop_names_extracted() {
  let root = parse_body(
    r#"
:::chart{kind="info" size="large"}
:::
"#,
  );
  assert_eq!(find_block(&root).prop_names(), vec!["kind", "size"]);
}

#[test]
fn prop_value_bare_ident() {
  let root = parse_body(
    r#"
:::flashcard{revealed=true disabled=false}
:::
"#,
  );
  assert_eq!(find_block(&root).prop_names(), vec!["revealed", "disabled"]);
}

#[test]
fn prop_value_array() {
  let root = parse_body(
    r#"
:::chart{data=[1, 2, 3]}
:::
"#,
  );
  assert_eq!(find_block(&root).prop_names(), vec!["data"]);
}

#[test]
fn prop_value_dict() {
  let root = parse_body(
    r#"
:::chart{config={color: "red", size: 10}}
:::
"#,
  );
  assert_eq!(find_block(&root).prop_names(), vec!["config"]);
}

#[test]
fn prop_value_nested_array() {
  let root = parse_body(
    r#"
:::chart{matrix=[[1, 2], [3, 4]]}
:::
"#,
  );
  assert_eq!(find_block(&root).prop_names(), vec!["matrix"]);
}

#[test]
fn prop_value_negative_number() {
  let root = parse_body(
    r#"
:::widget{offset=-1}
:::
"#,
  );
  assert_eq!(find_block(&root).prop_names(), vec!["offset"]);
}

#[test]
fn prop_value_mixed() {
  let root = parse_body(
    r#"
:::comp{a=true b="hello" c=[1, 2] d=42}
:::
"#,
  );
  assert_eq!(find_block(&root).prop_names(), vec!["a", "b", "c", "d"]);
}

#[test]
fn prop_names_empty_without_block() {
  let root = parse_body(
    r#"
:::note
:::
"#,
  );
  assert!(find_block(&root).prop_names().is_empty());
}

/* validate - unknown component */

#[test]
fn unknown_component_emits_diagnostic() {
  let root = parse_body(
    r#"
:::my-widget
:::
"#,
  );
  let block = find_block(&root);
  let name = block.label().unwrap();
  let contract: Vec<CustomComponentTyp> = vec![];
  let mut diagnostics = Vec::new();
  validate(block.syntax(), name.as_str(), &contract, &mut diagnostics);
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnknownComponent { .. },
        ..
      }
    )),
    "expected UnknownComponent, got: {diagnostics:?}"
  );
}

#[test]
fn known_component_by_kebab_matches_pascal_contract() {
  let root = parse_body(
    r#"
:::video-embed
:::
"#,
  );
  let block = find_block(&root);
  let name = block.label().unwrap();
  let contract = vec![CustomComponentTyp {
    name: "VideoEmbed".to_string(),
    source: "./VideoEmbed.vue".to_string(),
    props: Some(vec![]),
    slots: vec![],
    deprecated: None,
    resource: None,
  }];
  let mut diagnostics = Vec::new();
  validate(block.syntax(), name.as_str(), &contract, &mut diagnostics);
  assert!(
    diagnostics.is_empty(),
    "expected no diagnostics, got: {diagnostics:?}"
  );
}

#[test]
fn missing_required_prop_emits_diagnostic() {
  let root = parse_body(
    r#"
:::chart
:::
"#,
  );
  let block = find_block(&root);
  let name = block.label().unwrap();
  let contract = vec![CustomComponentTyp {
    name: "Chart".to_string(),
    source: "./Chart.vue".to_string(),
    props: Some(vec![CustomComponentProp {
      name: "data".to_string(),
      typ_name: "string".to_string(),
      required: true,
      description: None,
    }]),
    slots: vec![],
    deprecated: None,
    resource: None,
  }];
  let mut diagnostics = Vec::new();
  validate(block.syntax(), name.as_str(), &contract, &mut diagnostics);
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::MissingRequiredProp { prop, .. }, .. } if prop == "data")),
    "expected MissingRequiredProp for 'data', got: {diagnostics:?}"
  );
}

#[test]
fn unknown_prop_emits_diagnostic() {
  let root = parse_body(
    r#"
:::chart{extra="val"}
:::
"#,
  );
  let block = find_block(&root);
  let name = block.label().unwrap();
  let contract = vec![CustomComponentTyp {
    name: "Chart".to_string(),
    source: "./Chart.vue".to_string(),
    props: Some(vec![]),
    slots: vec![],
    deprecated: None,
    resource: None,
  }];
  let mut diagnostics = Vec::new();
  validate(block.syntax(), name.as_str(), &contract, &mut diagnostics);
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::UnknownProp { prop, .. }, .. } if prop == "extra")),
    "expected UnknownProp for 'extra', got: {diagnostics:?}"
  );
}

/* callouts */

#[test]
fn callout_skipped() {
  let root = parse_body(
    r#"
::: note
content
:::
"#,
  );
  let block = find_block(&root);
  let name = block.label().unwrap();
  let contract: Vec<CustomComponentTyp> = vec![];
  let mut diagnostics = Vec::new();
  validate(block.syntax(), name.as_str(), &contract, &mut diagnostics);
  assert!(
    diagnostics.is_empty(),
    "callouts should produce no diagnostics"
  );
}

#[test]
fn callout_with_contract_entry_is_validated() {
  // A callout name registered in the contract should be validated like any other component
  let root = parse_body(
    r#"
::: note{extra="val"}
content
:::
"#,
  );
  let block = find_block(&root);
  let name = block.label().unwrap();
  let contract = vec![CustomComponentTyp {
    name: "note".to_string(),
    source: "./Note.vue".to_string(),
    props: Some(vec![]),
    slots: vec![],
    deprecated: None,
    resource: None,
  }];
  let mut diagnostics = Vec::new();
  validate(block.syntax(), name.as_str(), &contract, &mut diagnostics);
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::UnknownProp { prop, .. }, .. } if prop == "extra")),
    "callout with contract entry should be validated; expected UnknownProp, got: {diagnostics:?}"
  );
}

/* deprecated */

#[test]
fn deprecated_component_emits_warning() {
  let root = parse_body(
    r#"
::: old-widget
:::
"#,
  );
  let block = find_block(&root);
  let name = block.label().unwrap();
  let contract = vec![CustomComponentTyp {
    name: "old-widget".to_string(),
    source: "./OldWidget.vue".to_string(),
    props: Some(vec![]),
    slots: vec![],
    deprecated: Some("use new-widget instead".to_string()),
    resource: None,
  }];
  let mut diagnostics = Vec::new();
  validate(block.syntax(), name.as_str(), &contract, &mut diagnostics);
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::DeprecatedComponent { .. },
        ..
      }
    )),
    "expected DeprecatedComponent, got: {diagnostics:?}"
  );
}

/* slots */

#[test]
fn unknown_slot_emits_warning() {
  let root = parse_body(
    r#"
::: flashcard
question
=== answer
the answer
:::
"#,
  );
  let block = find_block(&root);
  let name = block.label().unwrap();
  let contract = vec![CustomComponentTyp {
    name: "flashcard".to_string(),
    source: "./TdFlashcard.vue".to_string(),
    props: Some(vec![]),
    slots: vec!["key".to_string()],
    deprecated: None,
    resource: None,
  }];
  let mut diagnostics = Vec::new();
  validate(block.syntax(), name.as_str(), &contract, &mut diagnostics);
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic { kind: TdDiagnosticKind::UnknownSlot { slot, .. }, .. } if slot == "answer"
    )),
    "expected UnknownSlot for 'answer', got: {diagnostics:?}"
  );
}

#[test]
fn valid_slot_no_diagnostic() {
  let root = parse_body(
    r#"
::: flashcard
question
=== key
the answer
:::
"#,
  );
  let block = find_block(&root);
  let name = block.label().unwrap();
  let contract = vec![CustomComponentTyp {
    name: "flashcard".to_string(),
    source: "./TdFlashcard.vue".to_string(),
    props: Some(vec![]),
    slots: vec!["key".to_string()],
    deprecated: None,
    resource: None,
  }];
  let mut diagnostics = Vec::new();
  validate(block.syntax(), name.as_str(), &contract, &mut diagnostics);
  assert!(
    diagnostics.is_empty(),
    "valid slot should produce no diagnostics, got: {diagnostics:?}"
  );
}
