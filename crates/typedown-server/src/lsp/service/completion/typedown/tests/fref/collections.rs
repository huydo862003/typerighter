use super::utils::*;

/* fref completions inside list and dict collections */

// list[string] items suppress resource file completions
#[test]
fn fref_completion_should_suppress_resources_in_string_list_field() {
  let (content, offset) = cursor(
    r#"---
_type: Collection
tags:
  - t|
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

// list[number] items suppress resource file completions
#[test]
fn fref_completion_should_suppress_resources_in_number_list_field() {
  let (content, offset) = cursor(
    r#"---
_type: Collection
scores:
  - |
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

// dict[string, string] values suppress resource file completions
#[test]
fn fref_completion_should_suppress_resources_in_string_dict_field() {
  let (content, offset) = cursor(
    r#"---
_type: Collection
labels:
  key: v|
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

// list[Person] items in flow and block sequences suggest fref-wrapped schema candidates
#[test]
fn fref_completion_should_suggest_wrapped_candidates_for_schema_list_items() {
  let cases = [
    (
      r#"---
_type: Collection
authors: [|]
---
"#,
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
[Variable] vault"#,
    ),
    (
      r#"---
_type: Collection
authors: [fref("/alice.td"), |]
---
"#,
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
[Variable] vault"#,
    ),
    (
      r#"---
_type: Collection
authors:
  - |
---
"#,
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
[Variable] vault"#,
    ),
    (
      r#"---
_type: Collection
authors:
  - |
  - fref("/alice.td")
---
"#,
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

// dict[string, Person] values in flow and block mappings suggest fref-wrapped schema candidates
#[test]
fn fref_completion_should_suggest_wrapped_candidates_for_schema_dict_values() {
  let cases = [
    (
      r#"---
_type: Collection
members_by_role: {lead: |}
---
"#,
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
[Variable] vault"#,
    ),
    (
      r#"---
_type: Collection
members_by_role: {lead: a|}
---
"#,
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
[Variable] vault"#,
    ),
    (
      r#"---
_type: Collection
members_by_role: {lead: fref("/alice.td"), backup: |}
---
"#,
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
[Variable] vault"#,
    ),
    (
      r#"---
_type: Collection
members_by_role:
  lead: |
---
"#,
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
[Variable] vault"#,
    ),
    (
      r#"---
_type: Collection
members_by_role:
  lead: a|
---
"#,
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
[Variable] vault"#,
    ),
    (
      r#"---
_type: Collection
members_by_role:
  lead: |
  backup: fref("/alice.td")
---
"#,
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
