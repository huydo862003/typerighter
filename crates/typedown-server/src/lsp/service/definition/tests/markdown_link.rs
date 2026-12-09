use super::utils::*;

/* markdown link and image definitions */

// Relative markdown link resolves to the target file
#[test]
fn definition_should_resolve_relative_markdown_link_to_target_file() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

[see alice](ali|ce.td)
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/alice.td [0:0-0:0]"#);
}

// External HTTP links return no definition
#[test]
fn definition_should_ignore_external_markdown_link() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

[external](https://exam|ple.com)
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"NONE"#);
}

// Dangling markdown links to missing files return no definition
#[test]
fn definition_should_ignore_dangling_markdown_link() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

[missing](nonexist|ent.td)
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"NONE"#);
}

// Reference-style markdown link jumps to its local link definition
#[test]
fn definition_should_resolve_reference_link_to_local_definition() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

See [Alice][al|ice].

[alice]: alice.td
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/file.td [7:0-1:13]"#);
}

// Reference link definition jumps to the target file
#[test]
fn definition_should_resolve_reference_link_definition_to_target_file() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

See [Alice][alice].

[al|ice]: alice.td
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/alice.td [0:0-0:0]"#);
}

// Markdown image link resolves to the target file
#[test]
fn definition_should_resolve_markdown_image_to_target_file() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

![photo](ali|ce.td)
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/alice.td [0:0-0:0]"#);
}

// Leading slash markdown link resolves from the vault root
#[test]
fn definition_should_resolve_absolute_markdown_link_from_vault_root() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

[see alice](/ali|ce.td)
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/alice.td [0:0-0:0]"#);
}

// Extensionless markdown link resolves to the .td file
#[test]
fn definition_should_resolve_extensionless_markdown_link_to_typedown_file() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

[see alice](ali|ce)
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/alice.td [0:0-0:0]"#);
}

// Link with a non-td extension does not fall back to appending .td
#[test]
fn definition_should_not_double_extend_markdown_link_with_wrong_extension() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

[see alice](ali|ce.md)
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"NONE"#);
}

// Cursor inside link text also resolves to the target file
#[test]
fn definition_should_resolve_markdown_link_when_cursor_is_on_link_text() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: "Test"
---

[see al|ice](alice.td)
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/alice.td [0:0-0:0]"#);
}
