use super::utils::*;

/* schema and field definitions */

// _type value resolves to the corresponding schema file
#[test]
fn definition_should_resolve_type_value_to_schema_file() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Per|son
name: Alice
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/_types/Person.td [0:0-0:0]"#);
}

// Field key jumps to the property definition in the schema file
#[test]
fn definition_should_resolve_field_key_to_schema_property() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
na|me: "Alice"
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/_types/Person.td [3:2-3:2]"#);
}

// Inherited field key jumps to the parent schema file where it is defined
#[test]
fn definition_should_resolve_inherited_field_to_parent_schema() {
  let root = get_vault_root();
  let types_root = root.join("_types");

  let contractor_schema = r#"---
_type: schema
_extends: Person
properties:
  agency:
    type: string
---
"#;

  let (content, offset) = extract_cursor(
    r#"---
_type: Contractor
na|me: "Alice"
agency: "Acme"
---
"#,
  );

  let (analysis, uri) = setup_with_extra_files(
    vec![(
      types_root.join("Contractor.td"),
      contractor_schema.to_string(),
    )],
    root.join("file.td"),
    content.clone(),
  );
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/_types/Person.td [3:2-3:2]"#);
}

// Reserved keys (_type, _label) do not trigger field key property lookup
#[test]
fn definition_should_not_resolve_reserved_field_key_as_property() {
  let (content, offset) = extract_cursor(
    r#"---
_ty|pe: Person
name: "Alice"
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"NONE"#);
}

// Plain string values have no definition target
#[test]
fn definition_should_not_resolve_plain_string_value() {
  let (content, offset) = extract_cursor(
    r#"---
_type: Person
name: Ali|ce
---
"#,
  );
  let (analysis, uri) = setup(&content);
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"NONE"#);
}

// _extends value resolves to the parent schema file
#[test]
fn definition_should_resolve_extends_value_to_parent_schema() {
  let root = get_vault_root();
  let types_root = root.join("_types");

  let (content, offset) = extract_cursor(
    r#"---
_type: schema
_extends: Per|son
properties:
  agency:
    type: string
---
"#,
  );

  let (analysis, uri) =
    setup_with_extra_files(vec![], types_root.join("Contractor.td"), content.clone());
  let output = get_definition_snapshot(&analysis, uri, &content, offset);
  assert_eq!(output, r#"/vault/_types/Person.td [0:0-0:0]"#);
}
