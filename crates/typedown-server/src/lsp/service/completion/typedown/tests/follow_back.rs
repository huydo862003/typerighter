use super::fixtures::*;
use lsp_types::CompletionResponse;

// Inside follow_back(Event, "|"), suggest declared field names of Event
#[test]
fn completion_follow_back_suggests_target_schema_fields() {
  let (content, offset) = cursor(
    r#"---
_type: schema
properties:
  events:
    type: list[Event]
    computed: (r) -> vault.from_node(r).follow_back(Event, "|")
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let params = make_params(uri, &content, offset);
  let Some(CompletionResponse::Array(items)) = completion(&analysis, params) else {
    panic!("expected completions inside follow_back field argument");
  };
  let labels: Vec<&str> = items.iter().map(|item| item.label.as_str()).collect();
  assert_eq!(labels, vec!["created_at", "date", "name", "start_time"]);
}

// Inside a list of string literals, suppress fref suggestions
#[test]
fn completion_string_literal_list_suppresses_fref() {
  let (content, offset) = cursor(
    r#"---
_type: Person
name: Alice
tags:
  - "|"
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let params = make_params(uri, &content, offset);
  let Some(CompletionResponse::Array(items)) = completion(&analysis, params) else {
    return;
  };
  let has_fref = items.iter().any(|item| item.label == "fref");
  assert!(
    !has_fref,
    "expected fref to be suppressed inside string literal list item"
  );
}
