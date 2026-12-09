use super::utils::get_semantic_tokens_snapshot;

/* Type Reference Highlighting */

// Type reference in _type field is highlighted as a TYPE token
#[test]
fn semantic_tokens_should_highlight_type_reference_in_type_field() {
  let output = get_semantic_tokens_snapshot(
    r#"---
_type: Person
name: "Alice"
---
"#,
  );
  assert_eq!(output, r#"[1:7 len=6] type "Person""#);
}

// Schema property type references are highlighted as TYPE tokens
#[test]
fn semantic_tokens_should_highlight_schema_property_type_references() {
  let output = get_semantic_tokens_snapshot(
    r#"---
_type: schema
properties:
  name:
    type: string
  age:
    type: number
---
"#,
  );
  assert_eq!(
    output,
    r#"[1:7 len=6] type "schema"
[4:10 len=6] type "string"
[6:10 len=6] type "number""#
  );
}

// Optional postfix types highlight the inner type identifier as a TYPE token
#[test]
fn semantic_tokens_should_highlight_optional_postfix_type_references() {
  let output = get_semantic_tokens_snapshot(
    r#"---
_type: schema
properties:
  email:
    type: string?
  due:
    type: date?
---
"#,
  );
  assert_eq!(
    output,
    r#"[1:7 len=6] type "schema"
[4:10 len=6] type "string"
[6:10 len=4] type "date""#
  );
}

// Non-type identifiers emit no semantic tokens
#[test]
fn semantic_tokens_should_omit_non_type_identifiers() {
  let output = get_semantic_tokens_snapshot(
    r#"---
active: true
value: self.name
---
"#,
  );
  assert_eq!(output, r#"NONE"#);
}
