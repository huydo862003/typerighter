use super::super::utils::{infer_field_typ, infer_root_typ, infer_schema_root_typ};

/* anonymous mapping literal narrowing */

// Anonymous mapping with mixed literal fields narrows each field to its literal type
#[test]
fn anonymous_mapping_should_narrow_all_literal_fields() {
  let output = infer_root_typ("typecheck/narrow_vault", "anonymous_mapping.td");
  assert_eq!(
    output,
    r#"type: { active: true, age: 30, name: "Alice", tags: list["a" | 3] }
diagnostics: (none)"#
  );
}

/* schema file top-level type */

// Top-level mapping in a schema file should type as schema_meta, not an ordinary product
#[test]
fn schema_file_root_mapping_should_be_schema_typ() {
  let output = infer_schema_root_typ("_types/Person.td");
  assert_eq!(
    output,
    r#"type: schema
diagnostics: (none)"#
  );
}

/* scalar literal types */

// String field value should narrow to a string literal type
#[test]
fn string_field_should_return_lit_string_typ() {
  let output = infer_field_typ("typecheck/my_vault", "valid_person.td", "name");
  assert_eq!(
    output,
    r#"type: "Alice"
diagnostics: (none)"#
  );
}

// Bool field value should narrow to a bool literal type
#[test]
fn bool_field_should_return_lit_bool_typ() {
  let output = infer_field_typ("typecheck/narrow_vault", "anonymous_mapping.td", "active");
  assert_eq!(
    output,
    r#"type: true
diagnostics: (none)"#
  );
}

// Number field value should narrow to a number literal type
#[test]
fn number_field_should_return_lit_number_typ() {
  let output = infer_field_typ("typecheck/my_vault", "valid_person.td", "age");
  assert_eq!(
    output,
    r#"type: 30
diagnostics: (none)"#
  );
}

// Sequence field should narrow to a list type
#[test]
fn sequence_field_should_return_list_typ() {
  let output = infer_field_typ("typecheck/narrow_vault", "anonymous_mapping.td", "tags");
  assert_eq!(
    output,
    r#"type: list["a" | 3]
diagnostics: (none)"#
  );
}

/* date and fref special cases */

// ISO date strings narrow to date type, not to a string literal
#[test]
fn date_string_field_should_return_date_typ() {
  let output = infer_field_typ("typecheck/my_vault", "valid_event.td", "date");
  assert_eq!(
    output,
    r#"type: date
diagnostics: (none)"#
  );
}

// fref field access should return the resource's schema type, not typ_typ
#[test]
fn fref_field_access_should_not_return_typ_typ() {
  let output = infer_field_typ("typecheck/narrow_vault", "article_fref_status.td", "status");
  assert_eq!(
    output,
    r#"type: "draft" | "published"
diagnostics: (none)"#
  );
}

// fref with a relative path should resolve relative to the file's directory, not vault root
#[test]
fn relative_fref_should_resolve_from_file_directory() {
  let output = infer_field_typ(
    "typecheck/narrow_vault",
    "subdir/with_relative_fref.td",
    "related",
  );
  assert_eq!(
    output,
    r#"type: Summary
diagnostics: (none)"#
  );
}
