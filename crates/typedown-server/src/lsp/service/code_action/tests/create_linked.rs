use super::utils::*;

/* create linked resource actions */

// Schema-typed frontmatter field offers create linked resource action for that schema
#[test]
fn code_action_should_offer_create_linked_for_schema_typed_field() {
  let (analysis, uri) = setup(
    r#"---
_type: Task
title: "hello"
assignee:
---
"#,
  );
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 3, 5));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new Person and link to assignee
  COMMAND _typerighter.createLinkedResource (Create new Person) [{"character":5,"filename":"","insertContext":{"kind":"frontmatterValue"},"line":3,"prompts":[{"default":"untitled","field":"filename","kind":"input","prompt":"New Person filename:"}],"schema":"Person","sourceUri":"file:///vault/file.td"}]"#
  );
}

// Plain string frontmatter field omits create linked resource action
#[test]
fn code_action_should_omit_create_linked_for_string_field() {
  let (analysis, uri) = setup("---\n_type: Task\ntitle: \"hello\"\n---\n");
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 2, 5));
  assert_eq!(output, r#"NONE"#);
}

// Cursor inside markdown body offers create new file and link here action
#[test]
fn code_action_should_offer_create_linked_in_markdown_body() {
  let (analysis, uri) = setup("---\n_type: Task\ntitle: \"hello\"\n---\nSome prose here\n");
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 4, 5));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new file and link here
  COMMAND _typerighter.createLinkedResource (Create linked resource) [{"character":5,"filename":"","insertContext":{"kind":"markdownBody"},"line":4,"prompts":[{"choices":["Person","Task"],"field":"schema","kind":"select","prompt":"Schema:"},{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"","sourceUri":"file:///vault/file.td"}]"#
  );
}

// Cursor inside frontmatter omits the markdown body create linked action
#[test]
fn code_action_should_omit_markdown_body_create_linked_inside_frontmatter() {
  let (analysis, uri) = setup("---\n_type: Task\ntitle: \"hello\"\n---\n");
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 1, 2));
  assert_eq!(output, r#"NONE"#);
}

// Markdown body create linked action includes a schema select prompt
#[test]
fn code_action_should_include_schema_select_prompt_for_markdown_body() {
  let (analysis, uri) = setup("---\n_type: Task\ntitle: \"hello\"\n---\nSome text\n");
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 4, 5));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new file and link here
  COMMAND _typerighter.createLinkedResource (Create linked resource) [{"character":5,"filename":"","insertContext":{"kind":"markdownBody"},"line":4,"prompts":[{"choices":["Person","Task"],"field":"schema","kind":"select","prompt":"Schema:"},{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"","sourceUri":"file:///vault/file.td"}]"#
  );
}
