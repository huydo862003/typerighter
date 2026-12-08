use super::utils::*;

/* suppression of bare resource completions outside fref contexts */

// Typing inside a string field does not suggest bare resource items
#[test]
fn fref_completion_should_suppress_bare_resources_when_typing_in_string_field() {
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

// Empty string field does not suggest resource items
#[test]
fn fref_completion_should_suppress_resources_in_empty_string_field() {
  let (content, offset) = cursor(
    r#"---
_type: Person
name: |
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

// Number field does not suggest resource items
#[test]
fn fref_completion_should_suppress_resources_in_number_field() {
  let (content, offset) = cursor(
    r#"---
_type: Person
age: |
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

// Inline object field does not suggest resource items
#[test]
fn fref_completion_should_suppress_resources_in_inline_object_field() {
  let (content, offset) = cursor(
    r#"---
_type: PersonWithAddress
address: |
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

// Quoted string literal value does not suggest resource items
#[test]
fn fref_completion_should_suppress_resources_inside_quoted_string_value() {
  let (content, offset) = cursor(
    r#"---
_type: Person
name: "ali|"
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
