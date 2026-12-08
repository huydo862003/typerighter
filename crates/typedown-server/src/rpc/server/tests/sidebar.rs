use super::utils::{get_sidebar_change_snapshot, make_item};

/* Sidebar Metadata Change Detection */

// Changing show_in_search flag is detected as a sidebar metadata change
#[test]
fn sidebar_metadata_should_detect_show_in_search_change() {
  let old_item = make_item(Some("Page"), true);
  let new_item = make_item(Some("Page"), false);
  let output = get_sidebar_change_snapshot(Some(&old_item), Some(&new_item));
  assert_eq!(output, r#"CHANGED"#);
}

// Matching sidebar fields report no change
#[test]
fn sidebar_metadata_should_report_unchanged_when_fields_match() {
  let old_item = make_item(Some("Page"), true);
  let new_item = make_item(Some("Page"), true);
  let output = get_sidebar_change_snapshot(Some(&old_item), Some(&new_item));
  assert_eq!(output, r#"UNCHANGED"#);
}
