use super::utils::{CONTENT_ALICE, CONTENT_WITH_FREF, get_will_rename_snapshot, setup};

/* Content File Renames */

// Renaming a content file updates fref references pointing to it
#[test]
fn will_rename_files_should_update_fref_references_for_content_file() {
  let analysis = setup(CONTENT_WITH_FREF);
  let output = get_will_rename_snapshot(&analysis, "alice.td", "bob.td");
  assert_eq!(output, r#"EDIT /vault/file.td [2:14-2:24] -> "./bob.td""#);
}

// Renaming a content file to a nested directory updates fref references with the full path
#[test]
fn will_rename_files_should_update_fref_with_nested_path_when_content_moves() {
  let analysis = setup(CONTENT_WITH_FREF);
  let output = get_will_rename_snapshot(&analysis, "alice.td", "people/alice.td");
  assert_eq!(
    output,
    r#"EDIT /vault/file.td [2:14-2:24] -> "./people/alice.td""#
  );
}

// Renaming a file not tracked in the project returns no edits
#[test]
fn will_rename_files_should_ignore_untracked_file() {
  let analysis = setup(CONTENT_ALICE);
  let output = get_will_rename_snapshot(&analysis, "unknown.td", "other.td");
  assert_eq!(output, r#"NONE"#);
}
