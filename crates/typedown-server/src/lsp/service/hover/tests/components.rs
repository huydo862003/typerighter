use super::utils::*;

/* container component hover */

// Hovering a container component name displays its source and property descriptions
#[test]
fn hover_should_show_property_description_for_component() {
  let contract_json = r#"{
      "TdAlert": {
        "source": "./TdAlert.vue",
        "props": {
          "kind": {
            "schema": { "type": ["string", "null"] },
            "description": "The alert variant to display"
          }
        }
      }
    }"#;
  let (content, offset) = extract_cursor(
    r#"---
---
::: td-al|ert
:::
"#,
  );
  let (analysis, uri) = setup_with_contract(&content, contract_json);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"**td-alert**

Source: `./TdAlert.vue`

**Props:**
- `kind`: `string?` - The alert variant to display"#
  );
}

// Hovering a component property without a description omits the description separator
#[test]
fn hover_should_omit_description_separator_when_component_property_has_no_description() {
  let contract_json = r#"{
      "TdAlert": {
        "source": "./TdAlert.vue",
        "props": {
          "kind": {
            "schema": { "type": ["string", "null"] }
          }
        }
      }
    }"#;
  let (content, offset) = extract_cursor(
    r#"---
---
::: td-al|ert
:::
"#,
  );
  let (analysis, uri) = setup_with_contract(&content, contract_json);
  let output = get_hover_snapshot(&analysis, uri, &content, offset);
  assert_eq!(
    output,
    r#"**td-alert**

Source: `./TdAlert.vue`

**Props:**
- `kind`: `string?`"#
  );
}
