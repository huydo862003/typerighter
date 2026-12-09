use super::utils::*;

/* custom component diagnostics */

// Unregistered container component reports unknown-component
#[test]
fn diagnostics_should_report_unknown_component() {
  let analysis = setup_with_contract(
    r#":::my-widget
:::
"#,
    r#"{"KnownWidget":{"source":"./KnownWidget.vue","props":{}}}"#,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(
    output,
    r#"/vault/file.td [0:0-1:3] WARN unknown-component: Unknown component "my-widget"
/vault/file.td [0:0-1:3] WARN unknown-component: Unknown component "my-widget""#
  );
}

// Component missing a required prop reports missing-required-prop
#[test]
fn diagnostics_should_report_missing_required_component_property() {
  let contract =
    r#"{"Chart":{"source":"./Chart.vue","props":{"data":{"schema":{"type":"string"}}}}}"#;
  let analysis = setup_with_contract(
    r#":::chart
:::
"#,
    contract,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(
    output,
    r#"/vault/file.td [0:0-1:3] WARN missing-required-prop: Missing required prop "data" on component "chart"
/vault/file.td [0:0-1:3] WARN missing-required-prop: Missing required prop "data" on component "chart""#
  );
}

// Known component with satisfied props produces zero diagnostics
#[test]
fn diagnostics_should_accept_known_component() {
  let contract = r#"{"Chart":{"source":"./Chart.vue","props":{}}}"#;
  let analysis = setup_with_contract(
    ":::chart
:::
",
    contract,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(output, r#"NONE"#);
}

// Component passed an undeclared prop reports unknown-prop
#[test]
fn diagnostics_should_report_unknown_component_property() {
  let contract = r#"{"Chart":{"source":"./Chart.vue","props":{}}}"#;
  let analysis = setup_with_contract(
    r#":::chart {extra="val"}
:::
"#,
    contract,
  );
  let output = get_diagnostics_snapshot(&analysis);
  assert_eq!(
    output,
    r#"/vault/file.td [0:0-1:3] WARN unknown-prop: Unknown prop "extra" on component "chart"
/vault/file.td [0:0-1:3] WARN unknown-prop: Unknown prop "extra" on component "chart""#
  );
}
