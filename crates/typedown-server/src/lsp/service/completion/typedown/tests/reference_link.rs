use super::fixtures::*;
use lsp_types::CompletionResponse;

#[test]
fn completion_reference_link_label_suggests_definitions() {
  let (content, offset) = cursor(
    r#"---
_type: Person
name: "Test"
---

See [Alice][al|].

[alice]: alice.td
"#,
  );
  let (analysis, uri) = setup(&content);
  let params = make_params(uri, &content, offset);

  let response = completion(&analysis, params);
  let Some(CompletionResponse::Array(items)) = response else {
    panic!("expected completion items for reference link label");
  };
  let labels: Vec<&str> = items.iter().map(|item| item.label.as_str()).collect();
  assert!(
    labels.contains(&"alice"),
    "expected 'alice' label in: {:?}",
    labels
  );
}

#[test]
fn completion_reference_link_definition_url_suggests_files() {
  let (content, offset) = cursor(
    r#"---
_type: Person
name: "Test"
---

[alice]: al|
"#,
  );
  let (analysis, uri) = setup(&content);
  let params = make_params(uri, &content, offset);

  let response = completion(&analysis, params);
  let Some(CompletionResponse::Array(items)) = response else {
    panic!("expected completion items for reference link definition URL");
  };
  assert!(
    !items.is_empty(),
    "expected file suggestions in reference link definition"
  );
}
