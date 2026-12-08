use super::utils::*;

/* wiki link definitions */

// Wiki link resolves to the target file
#[test]
fn definition_should_resolve_wiki_link_to_target_file() {
  let root = get_vault_root();
  let source_path = root.join("source.td");

  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: Alice
---

See [[ali|ce]] for details.
"#,
  );

  let alice_content = r#"---
_type: Person
name: Alice
---
"#;

  let (analysis, uri) = setup_with_extra_files(
    vec![(root.join("alice.td"), alice_content.to_string())],
    source_path,
    content.clone(),
  );
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/alice.td [0:0-0:0]"#);
}

// Wiki link with heading fragment jumps to the heading location
#[test]
fn definition_should_resolve_wiki_link_heading_fragment_to_heading() {
  let root = get_vault_root();
  let source_path = root.join("source.td");

  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: Alice
---

See [[target#My |Heading]] for details.
"#,
  );

  let target_content = r#"---
_type: Person
name: Bob
---

## My Heading

Some text.
"#;

  let (analysis, uri) = setup_with_extra_files(
    vec![(root.join("target.td"), target_content.to_string())],
    source_path,
    content.clone(),
  );
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/target.td [5:0-1:9]"#);
}

// Wiki link with block identifier fragment jumps to the block identifier location
#[test]
fn definition_should_resolve_wiki_link_block_identifier_fragment_to_block_identifier() {
  let root = get_vault_root();
  let source_path = root.join("source.td");

  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: Alice
---

See [[target#^my-|block]] for details.
"#,
  );

  let target_content = r#"---
_type: Person
name: Bob
---

Some paragraph. ^my-block
"#;

  let (analysis, uri) = setup_with_extra_files(
    vec![(root.join("target.td"), target_content.to_string())],
    source_path,
    content.clone(),
  );
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/target.td [5:16-1:5]"#);
}

// Unresolved wiki link returns no definition
#[test]
fn definition_should_ignore_unresolved_wiki_link() {
  let root = get_vault_root();
  let source_path = root.join("source.td");

  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: Alice
---

See [[does-not-ex|ist]] for details.
"#,
  );

  let (analysis, uri) = setup_with_extra_files(vec![], source_path, content.clone());
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"NONE"#);
}
