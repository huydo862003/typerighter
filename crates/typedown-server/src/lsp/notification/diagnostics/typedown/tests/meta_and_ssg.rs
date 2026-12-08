use super::utils::*;

/* _meta and _ssg diagnostics */

// _meta.title with wrong type produces a type mismatch diagnostic
#[test]
fn diagnostics_should_report_type_mismatch_for_meta_title() {
  let analysis = setup(
    r#"---
_type: Person
_meta:
  title: 42
name: "Alice"
age: 30
---
"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(
    output,
    r#"/vault/file.td [3:9-3:11] ERROR field-typ-mismatch: Field 'title' type mismatch: expected string | null
/vault/file.td [3:9-3:11] ERROR field-typ-mismatch: Field 'title' type mismatch: expected string | null"#
  );
}

// Valid _meta title and description produce zero diagnostics
#[test]
fn diagnostics_should_accept_valid_meta_fields() {
  let analysis = setup(
    r#"---
_type: Person
_meta:
  title: "Custom Title"
  description: "Custom Description"
name: "Alice"
age: 30
---
"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(output, r#"NONE"#);
}

// Valid _meta with lang field produces zero diagnostics
#[test]
fn diagnostics_should_accept_valid_meta_lang_field() {
  let analysis = setup(
    r#"---
_type: Person
_meta:
  title: "Custom Title"
  lang: "vi"
name: "Alice"
age: 30
---
"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(output, r#"NONE"#);
}

// _meta.lang with non-string value produces field-typ-mismatch
#[test]
fn diagnostics_should_report_type_mismatch_for_meta_lang() {
  let analysis = setup(
    r#"---
_type: Person
_meta:
  lang: 42
name: "Alice"
age: 30
---
"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(
    output,
    r#"/vault/file.td [3:8-3:10] ERROR field-typ-mismatch: Field 'lang' type mismatch: expected string | null
/vault/file.td [3:8-3:10] ERROR field-typ-mismatch: Field 'lang' type mismatch: expected string | null"#
  );
}

// Valid _ssg boolean flags produce zero diagnostics
#[test]
fn diagnostics_should_accept_valid_ssg_flags() {
  let analysis = setup(
    r#"---
_type: Person
_ssg:
  show_in_sidebar: false
  show_in_search: false
  crawlable: false
name: "Alice"
age: 30
---
"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(output, r#"NONE"#);
}

// _ssg.crawlable with non-boolean value produces field-typ-mismatch
#[test]
fn diagnostics_should_report_type_mismatch_for_ssg_flag() {
  let analysis = setup(
    r#"---
_type: Person
_ssg:
  crawlable: "yes"
name: "Alice"
age: 30
---
"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(
    output,
    r#"/vault/file.td [3:13-3:18] ERROR field-typ-mismatch: Field 'crawlable' type mismatch: expected boolean
/vault/file.td [3:13-3:18] ERROR field-typ-mismatch: Field 'crawlable' type mismatch: expected boolean"#
  );
}

// Partial _ssg flags apply defaults and produce zero diagnostics
#[test]
fn diagnostics_should_accept_partial_ssg_flags_with_defaults() {
  let analysis = setup(
    r#"---
_type: Person
_ssg:
  show_in_sidebar: false
name: "Alice"
age: 30
---
"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(output, r#"NONE"#);
}
