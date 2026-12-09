use super::utils::*;

/* frontmatter field and schema hover */

// Hovering a string literal value displays its declared field type
#[test]
fn hover_should_show_declared_type_for_field_value() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Ali|ce"
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"```
string
```"#
  );
}

// Hovering a field key displays its field name and declared type
#[test]
fn hover_should_show_field_name_and_type_for_field_key() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
na|me: Alice
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"```
name: string
```"#
  );
}

// Hovering an optional field key displays its optional type marker
#[test]
fn hover_should_show_optional_marker_for_optional_field_key() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
nick|name: Bob
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"```
nickname: string
```"#
  );
}

// Hovering a _type schema name displays the schema name and sorted fields
#[test]
fn hover_should_show_schema_fields_for_type_value() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Per|son
name: "Alice"
age: 30
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"**Person**
```yaml
  age: number
  name: string
  nickname: string
```"#
  );
}

// Hovering a boolean literal value on an undeclared field displays its inferred literal type
#[test]
fn hover_should_show_type_for_boolean_literal_value() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Alice"
verified: tru|e
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"```
true
```"#
  );
}
