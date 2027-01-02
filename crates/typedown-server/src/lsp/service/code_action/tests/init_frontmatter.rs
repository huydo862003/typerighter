use super::utils::*;

/* schema initialization actions */

// Empty frontmatter delimiters offer initialization actions for available schemas
#[test]
fn code_action_should_offer_schema_initialization_for_empty_frontmatter() {
  let (analysis, uri) = setup("---\n---\n");
  let output = get_code_action_snapshot(&analysis, make_params(uri));
  assert_eq!(
    output,
    r#"ACTION [quickfix] Initialize as Person
  EDIT /vault/file.td [1:0-1:0] -> "_type: Person\n# _label: \"File\"\n# _icon: icon.file\nactive: false\nname: \"\"\n"
ACTION [quickfix] Initialize as Task
  EDIT /vault/file.td [1:0-1:0] -> "_type: Task\n# _label: \"File\"\n# _icon: icon.file\n# assignee: \"\"\nstatus: \"done\"\ntitle: \"\"\n""#
  );
}

// Populated frontmatter omits schema initialization actions
#[test]
fn code_action_should_omit_initialization_for_populated_frontmatter() {
  let (analysis, uri) = setup("---\n_type: Task\ntitle: \"hello\"\n---\n");
  let output = get_code_action_snapshot(&analysis, make_params(uri));
  assert_eq!(
    output,
    r#"ACTION [refactor] Create new Person and link to assignee
  COMMAND _typerighter.createLinkedResource (Create forward link) [{"character":0,"filename":"","insertContext":{"kind":"frontmatterValue"},"line":0,"prompts":[{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"Person","sourceUri":"file:///vault/file.td"}]"#
  );
}

// Generated initialization templates include schema fields and enum defaults
#[test]
fn code_action_should_generate_template_with_schema_fields_and_defaults() {
  let (analysis, uri) = setup("---\n---");
  let output = get_code_action_snapshot(&analysis, make_params(uri));
  assert_eq!(
    output,
    r#"ACTION [quickfix] Initialize as Person
  EDIT /vault/file.td [1:0-1:0] -> "_type: Person\n# _label: \"File\"\n# _icon: icon.file\nactive: false\nname: \"\"\n"
ACTION [quickfix] Initialize as Task
  EDIT /vault/file.td [1:0-1:0] -> "_type: Task\n# _label: \"File\"\n# _icon: icon.file\n# assignee: \"\"\nstatus: \"done\"\ntitle: \"\"\n""#
  );
}

// Empty file without delimiters inserts opening and closing --- at file start
#[test]
fn code_action_should_insert_frontmatter_delimiters_for_empty_file() {
  let (analysis, uri) = setup("");
  let output = get_code_action_snapshot(&analysis, make_params(uri));
  assert_eq!(
    output,
    r#"ACTION [quickfix] Initialize as Person
  EDIT /vault/file.td [0:0-0:0] -> "---\n_type: Person\n# _label: \"File\"\n# _icon: icon.file\nactive: false\nname: \"\"\n---\n"
ACTION [quickfix] Initialize as Task
  EDIT /vault/file.td [0:0-0:0] -> "---\n_type: Task\n# _label: \"File\"\n# _icon: icon.file\n# assignee: \"\"\nstatus: \"done\"\ntitle: \"\"\n---\n""#
  );
}

// Body-only file without frontmatter inserts delimited frontmatter at file start
#[test]
fn code_action_should_insert_frontmatter_at_start_for_body_only_file() {
  let (analysis, uri) = setup(
    "
Some prose content here.
",
  );
  let output = get_code_action_snapshot(&analysis, make_params(uri));
  assert_eq!(
    output,
    r#"ACTION [quickfix] Initialize as Person
  EDIT /vault/file.td [0:0-0:0] -> "---\n_type: Person\n# _label: \"File\"\n# _icon: icon.file\nactive: false\nname: \"\"\n---\n"
ACTION [quickfix] Initialize as Task
  EDIT /vault/file.td [0:0-0:0] -> "---\n_type: Task\n# _label: \"File\"\n# _icon: icon.file\n# assignee: \"\"\nstatus: \"done\"\ntitle: \"\"\n---\n"
ACTION [refactor] Create new file and link here
  COMMAND _typerighter.createLinkedResource (Create linked resource) [{"character":0,"filename":"","insertContext":{"kind":"markdownBody"},"line":0,"prompts":[{"choices":["Person","Task"],"field":"schema","kind":"select","prompt":"Schema:"},{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"","sourceUri":"file:///vault/file.td"}]"#
  );
}

// File with body content and a horizontal rule inserts frontmatter at file start
#[test]
fn code_action_should_insert_frontmatter_at_start_when_only_body_separator_exists() {
  let (analysis, uri) = setup(
    "Some content
---
More content
",
  );
  let output = get_code_action_snapshot(&analysis, make_params(uri));
  assert_eq!(
    output,
    r#"ACTION [quickfix] Initialize as Person
  EDIT /vault/file.td [0:0-0:0] -> "---\n_type: Person\n# _label: \"File\"\n# _icon: icon.file\nactive: false\nname: \"\"\n---\n"
ACTION [quickfix] Initialize as Task
  EDIT /vault/file.td [0:0-0:0] -> "---\n_type: Task\n# _label: \"File\"\n# _icon: icon.file\n# assignee: \"\"\nstatus: \"done\"\ntitle: \"\"\n---\n"
ACTION [refactor] Create new file and link here
  COMMAND _typerighter.createLinkedResource (Create linked resource) [{"character":0,"filename":"","insertContext":{"kind":"markdownBody"},"line":0,"prompts":[{"choices":["Person","Task"],"field":"schema","kind":"select","prompt":"Schema:"},{"default":"untitled","field":"filename","kind":"input","prompt":"Filename:"}],"schema":"","sourceUri":"file:///vault/file.td"}]"#
  );
}

// File with only an opening --- delimiter inserts template after line 0 without duplicating ---
#[test]
fn code_action_should_insert_inside_opening_delimiter_when_closing_is_missing() {
  let (analysis, uri) = setup(
    "---
",
  );
  let output = get_code_action_snapshot(&analysis, make_params(uri));
  assert_eq!(
    output,
    r#"ACTION [quickfix] Initialize as Person
  EDIT /vault/file.td [1:0-1:0] -> "_type: Person\n# _label: \"File\"\n# _icon: icon.file\nactive: false\nname: \"\"\n"
ACTION [quickfix] Initialize as Task
  EDIT /vault/file.td [1:0-1:0] -> "_type: Task\n# _label: \"File\"\n# _icon: icon.file\n# assignee: \"\"\nstatus: \"done\"\ntitle: \"\"\n""#
  );
}

// File with empty frontmatter fences inserts template inside existing delimiters
#[test]
fn code_action_should_insert_inside_existing_empty_frontmatter_delimiters() {
  let (analysis, uri) = setup(
    "---
---
",
  );
  let output = get_code_action_snapshot(&analysis, make_params(uri));
  assert_eq!(
    output,
    r#"ACTION [quickfix] Initialize as Person
  EDIT /vault/file.td [1:0-1:0] -> "_type: Person\n# _label: \"File\"\n# _icon: icon.file\nactive: false\nname: \"\"\n"
ACTION [quickfix] Initialize as Task
  EDIT /vault/file.td [1:0-1:0] -> "_type: Task\n# _label: \"File\"\n# _icon: icon.file\n# assignee: \"\"\nstatus: \"done\"\ntitle: \"\"\n""#
  );
}
