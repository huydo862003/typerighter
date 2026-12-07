use lsp_types::CompletionResponse;

use super::fixtures::*;

// [[|]] suggests note names from vault files
#[test]
fn completion_wiki_link_target_suggests_note_names() {
  let (content, offset) = cursor(
    r#"---
_type: Person
name: Alice
---

See [[|]] for details.
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let params = make_params(uri, &content, offset);
  let Some(CompletionResponse::Array(items)) = completion(&analysis, params) else {
    panic!("expected completion items inside wiki link");
  };
  let labels: Vec<&str> = items.iter().map(|item| item.label.as_str()).collect();
  assert!(
    labels.contains(&"alice"),
    "should suggest 'alice' note: {labels:?}"
  );
  assert!(
    labels.contains(&"birthday"),
    "should suggest 'birthday' note: {labels:?}"
  );
}

// [[|]] also suggests container component names when a contract is present
#[test]
fn completion_wiki_link_target_suggests_components() {
  let contract_json = r#"{
    "VideoEmbed": {
      "source": "./VideoEmbed.vue",
      "props": {}
    }
  }"#;
  let (content, offset) = cursor(
    r#"---
---
[[|]]
"#,
  );
  let (analysis, uri) = setup_with_contract(&content, contract_json);
  let params = make_params(uri, &content, offset);
  let Some(CompletionResponse::Array(items)) = completion(&analysis, params) else {
    panic!("expected completion items inside wiki link");
  };
  let labels: Vec<&str> = items.iter().map(|item| item.label.as_str()).collect();
  assert!(
    labels.contains(&"video-embed"),
    "should suggest 'video-embed' component: {labels:?}"
  );
}

// Same-file link [[#|]] does not crash and returns something or nothing gracefully
#[test]
fn completion_wiki_link_same_file_does_not_crash() {
  let (content, offset) = cursor(
    r#"---
_type: Person
name: Alice
---

## My Heading

See [[#|]] for self-link.
"#,
  );
  let (analysis, uri) = setup(&content);
  let params = make_params(uri, &content, offset);
  // should not panic, result can be Some or None
  let _ = completion(&analysis, params);
}
