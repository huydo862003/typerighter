use super::utils::*;

/* fref and markdown link hover */

// Hovering a fref path displays the target label, schema, and path
#[test]
fn hover_should_show_label_and_schema_for_fref_target() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: fref("ali|ce.td")
---
"#,
  );
  let (analysis, uri) = setup_with_alice(&content);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"**Alice Chen**

Person

`alice.td`"#
  );
}

// Hovering a markdown link displays the target label, schema, and resolved path
#[test]
fn hover_should_show_target_details_for_markdown_link() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

[see alice](ali|ce.td)
"#,
  );
  let (analysis, uri) = setup_with_alice(&content);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"**Alice Chen**

Person

`/vault/alice.td`"#
  );
}

// Hovering an external HTTP markdown link returns no hover
#[test]
fn hover_should_ignore_external_markdown_link() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

[external](https://exam|ple.com)
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"NONE"#);
}

// Hovering a dangling markdown link returns no hover
#[test]
fn hover_should_ignore_dangling_markdown_link() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

[missing](nonexist|ent.td)
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"NONE"#);
}

// Hovering plain markdown body text returns no hover
#[test]
fn hover_should_ignore_plain_markdown_body_text() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Alice"
age: 30
---

Some plain te|xt.
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"NONE"#);
}
