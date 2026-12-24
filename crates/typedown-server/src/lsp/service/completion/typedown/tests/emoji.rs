use super::fixtures::*;
use lsp_types::CompletionResponse;

/* emoji completion triggers */

// typing `:` in body should offer emoji completions
#[test]
fn completion_emoji_should_trigger_on_colon() {
  let (content, offset) = cursor(
    r#"---
---
:|
"#,
  );
  let (analysis, uri) = setup(&content);
  let params = make_params(uri, &content, offset);
  let Some(CompletionResponse::Array(items)) = completion(&analysis, params) else {
    panic!("expected completion items");
  };
  assert!(
    items.iter().any(|item| item.label == ":rocket:"),
    "should suggest :rocket: emoji"
  );
  assert!(
    items.iter().any(|item| item.label == ":heart:"),
    "should suggest :heart: emoji"
  );
}

// emoji detail should show the Unicode character
#[test]
fn completion_emoji_should_show_unicode_in_detail() {
  let (content, offset) = cursor(
    r#"---
---
:|
"#,
  );
  let (analysis, uri) = setup(&content);
  let params = make_params(uri, &content, offset);
  let Some(CompletionResponse::Array(items)) = completion(&analysis, params) else {
    panic!("expected completion items");
  };
  let rocket = items
    .iter()
    .find(|item| item.label == ":rocket:")
    .expect("should have :rocket:");
  assert_eq!(
    rocket.detail.as_deref(),
    Some("🚀"),
    "detail should be the emoji character"
  );
}

/* no emoji completion in frontmatter */

// colon in frontmatter should not trigger emoji
#[test]
fn completion_emoji_should_not_trigger_in_frontmatter() {
  let (content, offset) = cursor(
    r#"---
_type: |
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let params = make_params(uri, &content, offset);
  let result = completion(&analysis, params);
  if let Some(CompletionResponse::Array(items)) = result {
    assert!(
      !items.iter().any(|item| item.label == ":rocket:"),
      "should not suggest emoji in frontmatter"
    );
  }
}
