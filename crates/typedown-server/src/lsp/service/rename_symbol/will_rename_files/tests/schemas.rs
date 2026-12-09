use super::utils::{CONTENT_ALICE, get_will_rename_snapshot, setup};

/* Schema File Renames */

// Renaming a schema file updates _type references across referencing files
#[test]
fn will_rename_files_should_update_type_references_for_schema() {
  let analysis = setup(CONTENT_ALICE);
  let output = get_will_rename_snapshot(&analysis, "_types/Person.td", "_types/Human.td");
  assert_eq!(
    output,
    r#"EDIT /vault/alice.td [1:7-1:13] -> "Human"
EDIT /vault/file.td [1:7-1:13] -> "Human""#
  );
}

// Renaming a schema to outside the _types directory produces no edits
#[test]
fn will_rename_files_should_skip_edits_when_schema_moves_outside_types_directory() {
  let analysis = setup(CONTENT_ALICE);
  let output = get_will_rename_snapshot(&analysis, "_types/Person.td", "Person.td");
  assert_eq!(output, r#"NONE"#);
}

// Renaming a schema to a nested directory updates type references when stem changes
#[test]
fn will_rename_files_should_update_type_references_when_schema_moves_to_nested_directory() {
  let analysis = setup(CONTENT_ALICE);
  let output = get_will_rename_snapshot(&analysis, "_types/Person.td", "_types/nested/Human.td");
  assert_eq!(
    output,
    r#"EDIT /vault/alice.td [1:7-1:13] -> "Human"
EDIT /vault/file.td [1:7-1:13] -> "Human""#
  );
}
