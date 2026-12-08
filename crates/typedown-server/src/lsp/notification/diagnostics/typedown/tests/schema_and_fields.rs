use super::utils::*;

/* schema and required field diagnostics */

// Valid resource matching its schema produces zero diagnostics
#[test]
fn diagnostics_should_be_empty_for_valid_resource() {
  let analysis = setup(
    r#"---
_type: Person
name: "Alice"
age: 30
---
"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(output, r#"NONE"#);
}

// Unknown _type schema reports only unresolved-schema without cascading field errors
#[test]
fn diagnostics_should_report_only_unresolved_schema_for_unknown_type() {
  let analysis = setup(
    r#"---
_type: NonExistent
name: "Alice"
---
"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(
    output,
    r#"/vault/file.td [1:7-1:18] ERROR unresolved-schema: Cannot resolve type ' NonExistent'
/vault/file.td [1:7-1:18] ERROR unresolved-schema: Cannot resolve type ' NonExistent'"#
  );
}

// Resource missing a required field reports missing-required-field
#[test]
fn diagnostics_should_report_missing_required_field() {
  let analysis = setup(
    r#"---
_type: Person
name: "Alice"
---
"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(
    output,
    r#"/vault/file.td [1:0-2:13] ERROR missing-required-field: Missing required field 'age'
/vault/file.td [1:0-2:13] ERROR missing-required-field: Missing required field 'age'"#
  );
}
