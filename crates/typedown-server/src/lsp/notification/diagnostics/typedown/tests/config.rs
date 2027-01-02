use super::utils::*;

/* vault configuration diagnostics */

// Config with wrong type for version reports a diagnostic on typedown.yaml
#[test]
fn diagnostics_should_report_error_for_invalid_vault_configuration() {
  let analysis = setup_with_config(
    r"version: 42
",
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(
    output,
    r#"/vault/typedown.yaml [0:9-0:11] ERROR field-typ-mismatch: Field 'version' type mismatch: expected string"#
  );
}

// Valid vault configuration produces zero diagnostics
#[test]
fn diagnostics_should_be_empty_for_valid_vault_configuration() {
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
