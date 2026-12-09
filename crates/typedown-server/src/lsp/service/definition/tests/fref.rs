use super::utils::*;
use std::path::PathBuf;

/* fref path resolution */

// fref argument resolves to the target file
#[test]
fn definition_should_resolve_fref_argument_to_target_file() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: fref("ali|ce.td")
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/alice.td [0:0-0:0]"#);
}

// Leading slash fref path resolves from vault root
#[test]
fn definition_should_resolve_leading_slash_fref_from_vault_root() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: fref("/ali|ce.td")
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/alice.td [0:0-0:0]"#);
}

// Relative fref path resolves from the current file's directory
#[test]
fn definition_should_resolve_relative_fref_from_current_directory() {
  let root = get_vault_root();
  let sub_path = root.join("sub/file.td");
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: fref("./ali|ce.td")
---
"#,
  );

  let (analysis, uri) = setup_with_extra_files(
    vec![(root.join("sub/alice.td"), CONTENT_ALICE.to_string())],
    sub_path,
    content.clone(),
  );
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/sub/alice.td [0:0-0:0]"#);
}

// Bare fref path resolves relative to configured vault root_dir, not project root
#[test]
fn definition_should_resolve_fref_relative_to_configured_vault_root() {
  let project_root = PathBuf::from(if cfg!(windows) {
    "C:\\project"
  } else {
    "/project"
  });
  let configured_vault_root = project_root.join("vault");
  let types_root = configured_vault_root.join("_types");

  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: fref("ali|ce.td")
---
"#,
  );

  let nested_config = r#"version: "1"
vault:
  root_dir: "vault"
"#;

  let (analysis, uri) = setup_with_vault(
    project_root.clone(),
    vec![
      (
        project_root.join("typedown.yaml"),
        nested_config.to_string(),
      ),
      (types_root.join("Person.td"), SCHEMA_PERSON.to_string()),
      (
        configured_vault_root.join("alice.td"),
        CONTENT_ALICE.to_string(),
      ),
    ],
    configured_vault_root.join("file.td"),
    content.clone(),
  );
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/project/vault/alice.td [0:0-0:0]"#);
}
