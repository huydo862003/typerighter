use super::utils::*;

/* fref triggers and contextual wrapping */

// Empty value on a schema-typed field suggests fref-wrapped file candidates
#[test]
fn fref_completion_should_suggest_wrapped_candidates_for_empty_schema_field() {
  let (content, offset) = cursor(
    r#"---
_type: Directory
featured: |
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Class] Collection
[Class] Directory
[Class] Event
[Class] Person
[Class] TaskRef
[Function] fref | insert="fref(\"$1\")"
[Keyword] false
[Keyword] true
[Reference] Person: Alice Chen | detail="/alice.td" | insert="fref(\"/alice.td\")" | filter="/alice.td alice Alice Chen"
[Variable] alice
[Variable] birthday
[Variable] boolean
[Variable] date
[Variable] datetime
[Variable] dict
[Variable] file
[Variable] icon
[Variable] list
[Variable] math
[Variable] number
[Variable] schema
[Variable] self
[Variable] string
[Variable] time
[Variable] type
[Variable] vault"#
  );
}

// Typing in a schema-typed field value auto-suggests fref-wrapped file candidates
#[test]
fn fref_completion_should_suggest_wrapped_candidates_when_typing_in_schema_field() {
  let (content, offset) = cursor(
    r#"---
_type: Directory
featured: a|
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Class] Collection
[Class] Directory
[Class] Event
[Class] Person
[Class] TaskRef
[Function] fref | insert="fref(\"$1\")"
[Keyword] false
[Keyword] true
[Reference] Person: Alice Chen | detail="/alice.td" | insert="fref(\"/alice.td\")" | filter="/alice.td alice Alice Chen"
[Variable] alice
[Variable] birthday
[Variable] boolean
[Variable] date
[Variable] datetime
[Variable] dict
[Variable] file
[Variable] icon
[Variable] list
[Variable] math
[Variable] number
[Variable] schema
[Variable] self
[Variable] string
[Variable] time
[Variable] type
[Variable] vault"#
  );
}

// Nullable schema field (Person?) also auto-suggests fref-wrapped candidates on empty value
#[test]
fn fref_completion_should_suggest_wrapped_candidates_for_nullable_schema_field() {
  let (content, offset) = cursor(
    r#"---
_type: TaskRef
title: "Test"
assignee: |
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Class] Collection
[Class] Directory
[Class] Event
[Class] Person
[Class] TaskRef
[Function] fref | insert="fref(\"$1\")"
[Keyword] false
[Keyword] null
[Keyword] true
[Reference] Person: Alice Chen | detail="/alice.td" | insert="fref(\"/alice.td\")" | filter="/alice.td alice Alice Chen"
[Variable] alice
[Variable] birthday
[Variable] boolean
[Variable] date
[Variable] datetime
[Variable] dict
[Variable] file
[Variable] icon
[Variable] list
[Variable] math
[Variable] number
[Variable] schema
[Variable] self
[Variable] string
[Variable] time
[Variable] type
[Variable] vault"#
  );
}

// String-typed field does not suggest fref-wrapped file candidates
#[test]
fn fref_completion_should_omit_wrapped_file_candidates_for_string_field() {
  let (content, offset) = cursor(
    r#"---
_type: Person
name: a|
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Class] Collection
[Class] Directory
[Class] Event
[Class] Person
[Class] TaskRef
[Function] fref | insert="fref(\"$1\")"
[Keyword] false
[Keyword] true
[Variable] alice
[Variable] birthday
[Variable] boolean
[Variable] date
[Variable] datetime
[Variable] dict
[Variable] file
[Variable] icon
[Variable] list
[Variable] math
[Variable] number
[Variable] schema
[Variable] self
[Variable] string
[Variable] time
[Variable] type
[Variable] vault"#
  );
}

// Global fref function appears in unquoted expression position on a string field
#[test]
fn fref_completion_should_suggest_fref_function_in_unquoted_string_field() {
  let (content, offset) = cursor(
    r#"---
_type: Person
name: f|
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Class] Event
[Class] Person
[Class] PersonWithAddress
[Class] Task
[Function] fref | insert="fref(\"$1\")"
[Keyword] false
[Keyword] true
[Variable] boolean
[Variable] date
[Variable] datetime
[Variable] dict
[Variable] file
[Variable] icon
[Variable] list
[Variable] math
[Variable] number
[Variable] schema
[Variable] self
[Variable] string
[Variable] time
[Variable] type
[Variable] vault"#
  );
}

// Global fref function appears in unquoted expression position on a schema-typed field
#[test]
fn fref_completion_should_suggest_fref_function_in_unquoted_schema_field() {
  let (content, offset) = cursor(
    r#"---
_type: Task
assignee: f|
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Class] Event
[Class] Person
[Class] PersonWithAddress
[Class] Task
[Function] fref | insert="fref(\"$1\")"
[Keyword] false
[Keyword] null
[Keyword] true
[Variable] boolean
[Variable] date
[Variable] datetime
[Variable] dict
[Variable] file
[Variable] icon
[Variable] list
[Variable] math
[Variable] number
[Variable] schema
[Variable] self
[Variable] string
[Variable] time
[Variable] type
[Variable] vault"#
  );
}

// Quoted string literal on a schema-typed field suppresses fref completions
#[test]
fn fref_completion_should_suppress_fref_inside_string_literal_on_schema_field() {
  let (content, offset) = cursor(
    r#"---
_type: TaskRef
assignee: "f|"
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Class] Collection
[Class] Directory
[Class] Event
[Class] Person
[Class] TaskRef
[Keyword] false
[Keyword] null
[Keyword] true
[Variable] alice
[Variable] birthday
[Variable] boolean
[Variable] date
[Variable] datetime
[Variable] dict
[Variable] file
[Variable] icon
[Variable] list
[Variable] math
[Variable] number
[Variable] schema
[Variable] self
[Variable] string
[Variable] time
[Variable] type
[Variable] vault"#
  );
}

// Arbitrary function call string argument suppresses fref completions regardless of field type
#[test]
fn fref_completion_should_suppress_fref_inside_arbitrary_call_string_argument() {
  let cases = [
    (
      r#"---
_type: Directory
featured: f("|")
---
"#,
      r#"[Class] Collection
[Class] Directory
[Class] Event
[Class] Person
[Class] TaskRef
[Keyword] false
[Keyword] true
[Variable] alice
[Variable] birthday
[Variable] boolean
[Variable] date
[Variable] datetime
[Variable] dict
[Variable] file
[Variable] icon
[Variable] list
[Variable] math
[Variable] number
[Variable] schema
[Variable] self
[Variable] string
[Variable] time
[Variable] type
[Variable] vault"#,
    ),
    (
      r#"---
_type: Person
name: f("|")
---
"#,
      r#"[Class] Collection
[Class] Directory
[Class] Event
[Class] Person
[Class] TaskRef
[Keyword] false
[Keyword] true
[Variable] alice
[Variable] birthday
[Variable] boolean
[Variable] date
[Variable] datetime
[Variable] dict
[Variable] file
[Variable] icon
[Variable] list
[Variable] math
[Variable] number
[Variable] schema
[Variable] self
[Variable] string
[Variable] time
[Variable] type
[Variable] vault"#,
    ),
  ];
  for (raw_input, expected_output) in cases {
    let (content, offset) = cursor(raw_input);
    let (analysis, uri) = setup_with_content(&content);
    let output = get_completion_snapshot(&analysis, uri, &content, offset);
    assert_eq!(output, expected_output);
  }
}
