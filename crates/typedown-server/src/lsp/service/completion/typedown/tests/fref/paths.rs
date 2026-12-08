use super::utils::*;

/* fref path resolution and formatting */

// fref completion filters candidate files by the declared schema type of the field
#[test]
fn fref_completion_should_filter_candidates_by_declared_field_type() {
  let (content, offset) = cursor(
    r#"---
_type: Directory
featured: fref("|")
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Reference] Alice Chen | detail="/alice.td" | insert="/alice.td" | filter="/alice.td alice Alice Chen""#
  );
}

// fref completions use vault-root-relative paths when vault.root_dir is a subdirectory
#[test]
fn fref_completion_should_use_vault_root_relative_paths() {
  let (content, offset) = cursor(
    r#"---
_type: Directory
featured: fref("|")
---
"#,
  );
  let (analysis, uri) = setup_nested_vault(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Reference] Alice Chen | detail="/alice.td" | insert="/alice.td" | filter="/alice.td alice Alice Chen""#
  );
}

// fref completion uses _label as display label, vault-relative path as detail, and includes basename in filterText
#[test]
fn fref_completion_should_include_display_label_and_filter_text() {
  let (content, offset) = cursor(
    r#"---
_type: Directory
featured: fref("|")
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Reference] Alice Chen | detail="/alice.td" | insert="/alice.td" | filter="/alice.td alice Alice Chen""#
  );
}

// Unquoted fref(|) wraps the inserted path in double quotes
#[test]
fn fref_completion_should_quote_path_when_argument_is_unquoted() {
  let (content, offset) = cursor(
    r#"---
_type: Directory
featured: fref(|)
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Reference] Alice Chen | detail="/alice.td" | insert="\"/alice.td\"" | filter="/alice.td alice Alice Chen""#
  );
}

// fref inside a nested call argument suggests file paths even when top-level field is not schema-typed
#[test]
fn fref_completion_should_suggest_paths_inside_nested_call_argument() {
  let cases = [
    (
      r#"---
_type: TaskRef
title: ((person) -> "hello")(fref("|"))
---
"#,
      r#"[Reference] Alice Chen | detail="/alice.td" | insert="/alice.td" | filter="/alice.td alice Alice Chen"
[Reference] birthday | detail="/birthday.td" | insert="/birthday.td" | filter="/birthday.td birthday"
[Reference] file | detail="/file.td" | insert="/file.td" | filter="/file.td file""#,
    ),
    (
      r#"---
_type: TaskRef
title: ((person) -> "hello")(fref(|))
---
"#,
      r#"[Reference] Alice Chen | detail="/alice.td" | insert="\"/alice.td\"" | filter="/alice.td alice Alice Chen"
[Reference] birthday | detail="/birthday.td" | insert="\"/birthday.td\"" | filter="/birthday.td birthday"
[Reference] file | detail="/file.td" | insert="\"/file.td\"" | filter="/file.td file""#,
    ),
  ];
  for (raw_input, expected_output) in cases {
    let (content, offset) = cursor(raw_input);
    let (analysis, uri) = setup_with_content(&content);
    let output = get_completion_snapshot(&analysis, uri, &content, offset);
    assert_eq!(output, expected_output);
  }
}

// Partial unquoted fref(some|) uses text_edit to replace the existing token with a quoted path
#[test]
fn fref_completion_should_replace_and_quote_partial_unquoted_argument_via_text_edit() {
  let (content, offset) = cursor(
    r#"---
_type: Directory
featured: fref(some|)
---
"#,
  );
  let (analysis, uri) = setup_with_content(&content);
  let output = get_completion_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"[Reference] Alice Chen | detail="/alice.td" | edit=[2:15-2:19]=>"\"/alice.td\"" | filter="/alice.td alice Alice Chen""#
  );
}
