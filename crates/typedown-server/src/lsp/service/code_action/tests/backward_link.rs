use super::utils::*;

/* backward link actions */

// Resource whose schema is referenced by another schema offers a backward link action
#[test]
fn code_action_should_offer_backward_link_when_referencing_schema_exists() {
  let (analysis, uri) = setup_with_schemas(
    r#"---
_type: Person
name: "Alice"
---
"#,
    &[("Pet", SCHEMA_PET)],
  );
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 2, 0));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new file linking back here
  COMMAND _typerighter.createLinkedResource (Create backward link) [{"character":0,"filename":"","insertContext":{"field":"","kind":"backwardLink","source_schema":"Person"},"line":2,"prompts":[{"choices":["Pet","Task"],"field":"schema","kind":"select","prompt":"Schema to create:"},{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"","sourceUri":"file:///vault/file.td"}]"#
  );
}

// Resource whose schema is not referenced by any other schema omits backward link action
#[test]
fn code_action_should_omit_backward_link_when_no_schema_references_target() {
  let (analysis, uri) = setup(
    r#"---
_type: Task
title: "hello"
---
"#,
  );
  let output = get_code_action_snapshot(&analysis, make_params_at(uri, 2, 0));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new Person and link to assignee
  COMMAND _typerighter.createLinkedResource (Create forward link) [{"character":0,"filename":"","insertContext":{"kind":"frontmatterValue"},"line":2,"prompts":[{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"Person","sourceUri":"file:///vault/file.td"}]"#
  );
}
