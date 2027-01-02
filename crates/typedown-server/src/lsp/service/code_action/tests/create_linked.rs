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
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new Person and link to assignee
  COMMAND _typerighter.createLinkedResource (Create forward link) [{"character":5,"filename":"","insertContext":{"kind":"frontmatterValue"},"line":2,"prompts":[{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"Person","sourceUri":"file:///vault/file.td"}]"#
  );
}

// Cursor inside markdown body offers create new file and link here action
#[test]
fn code_action_should_offer_create_linked_in_markdown_body() {
  let (analysis, uri) = setup("---\n_type: Task\ntitle: \"hello\"\n---\nSome prose here\n");
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 4, 5));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new Person and link to assignee
  COMMAND _typerighter.createLinkedResource (Create forward link) [{"character":5,"filename":"","insertContext":{"kind":"frontmatterValue"},"line":4,"prompts":[{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"Person","sourceUri":"file:///vault/file.td"}]
ACTION [refactor] Create new file and link here
  COMMAND _typerighter.createLinkedResource (Create linked resource) [{"character":5,"filename":"","insertContext":{"kind":"markdownBody"},"line":4,"prompts":[{"choices":["Person","Task"],"field":"schema","kind":"select","prompt":"Schema:"},{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"","sourceUri":"file:///vault/file.td"}]"#
  );
}

// Cursor inside frontmatter omits the markdown body create linked action
#[test]
fn code_action_should_omit_markdown_body_create_linked_inside_frontmatter() {
  let (analysis, uri) = setup("---\n_type: Task\ntitle: \"hello\"\n---\n");
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 1, 2));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new Person and link to assignee
  COMMAND _typerighter.createLinkedResource (Create forward link) [{"character":2,"filename":"","insertContext":{"kind":"frontmatterValue"},"line":1,"prompts":[{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"Person","sourceUri":"file:///vault/file.td"}]"#
  );
}

// Markdown body create linked action includes a schema select prompt
#[test]
fn code_action_should_include_schema_select_prompt_for_markdown_body() {
  let (analysis, uri) = setup("---\n_type: Task\ntitle: \"hello\"\n---\nSome text\n");
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 4, 5));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new Person and link to assignee
  COMMAND _typerighter.createLinkedResource (Create forward link) [{"character":5,"filename":"","insertContext":{"kind":"frontmatterValue"},"line":4,"prompts":[{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"Person","sourceUri":"file:///vault/file.td"}]
ACTION [refactor] Create new file and link here
  COMMAND _typerighter.createLinkedResource (Create linked resource) [{"character":5,"filename":"","insertContext":{"kind":"markdownBody"},"line":4,"prompts":[{"choices":["Person","Task"],"field":"schema","kind":"select","prompt":"Schema:"},{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"","sourceUri":"file:///vault/file.td"}]"#
  );
}

const SCHEMA_BOARD: &str = r#"---
_type: schema
properties:
  title:
    type: string
  owner:
    type: Person?
  reviewers:
    type: list[Person]
---
"#;

const SCHEMA_TEAM: &str = r#"---
_type: schema
properties:
  name:
    type: string
  members:
    type: list[Person]
---
"#;

// List-of-link field (block list) offers frontmatterListItem create linked action
#[test]
fn code_action_should_offer_forward_link_for_block_list_field() {
  let (analysis, uri) = setup_with_schemas(
    "---\n_type: Board\nreviewers:\n  -\n---\n",
    &[("Board", SCHEMA_BOARD)],
  );
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 2, 5));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new Person and link to reviewers
  COMMAND _typerighter.createLinkedResource (Create new Person) [{"character":5,"filename":"","insertContext":{"kind":"frontmatterListItem"},"line":2,"prompts":[{"default":"untitled","field":"filename","kind":"input","prompt":"New Person filename:"}],"schema":"Person","sourceUri":"file:///vault/file.td"}]"#
  );
}

// List-of-link field (flow list) offers frontmatterListItem create linked action
#[test]
fn code_action_should_offer_forward_link_for_flow_list_field() {
  let (analysis, uri) = setup_with_schemas(
    "---\n_type: Board\nreviewers: []\n---\n",
    &[("Board", SCHEMA_BOARD)],
  );
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 2, 5));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new Person and link to reviewers
  COMMAND _typerighter.createLinkedResource (Create new Person) [{"character":5,"filename":"","insertContext":{"kind":"frontmatterListItem"},"line":2,"prompts":[{"default":"untitled","field":"filename","kind":"input","prompt":"New Person filename:"}],"schema":"Person","sourceUri":"file:///vault/file.td"}]"#
  );
}

// Multiple forward-link fields not typed out yet prompt user to select a field
#[test]
fn code_action_should_prompt_when_multiple_forward_link_fields_not_typed_yet() {
  let (analysis, uri) = setup_with_schemas(
    "---\n_type: Board\ntitle: \"Sprint\"\n---\n",
    &[("Board", SCHEMA_BOARD)],
  );
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 2, 2));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new file linking forward
  COMMAND _typerighter.createLinkedResource (Create forward link) [{"character":2,"filename":"","insertContext":{"kind":"frontmatterValue"},"line":2,"prompts":[{"choices":["owner (Person)","reviewers (Person)"],"field":"field","kind":"select","prompt":"Field to link from:"},{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"","sourceUri":"file:///vault/file.td"}]"#
  );
}

// Single list-of-link field not typed out yet uses frontmatterListItem
#[test]
fn code_action_should_offer_list_forward_link_when_field_not_typed_yet() {
  let (analysis, uri) = setup_with_schemas(
    "---\n_type: Team\nname: \"Core\"\n---\n",
    &[("Team", SCHEMA_TEAM)],
  );
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 2, 2));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new Person and link to members
  COMMAND _typerighter.createLinkedResource (Create forward link) [{"character":2,"filename":"","insertContext":{"kind":"frontmatterListItem"},"line":2,"prompts":[{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"Person","sourceUri":"file:///vault/file.td"}]"#
  );
}
