use super::utils::{
  CONTENT_WITH_ASSET_FREF, CONTENT_WITH_INLINE_ASSET_FREF, get_will_rename_snapshot,
  setup_with_extra_files,
};

/* Asset File Renames */

// Renaming an asset inside _assets/ updates fref references pointing to it
#[test]
fn will_rename_files_should_update_fref_when_asset_in_assets_directory_renames() {
  let analysis = setup_with_extra_files(
    CONTENT_WITH_ASSET_FREF,
    vec![("_assets/icon.svg", "<svg></svg>")],
  );
  let output = get_will_rename_snapshot(&analysis, "_assets/icon.svg", "_assets/logo.svg");
  assert_eq!(
    output,
    r#"EDIT /vault/file.td [3:14-3:32] -> "./_assets/logo.svg""#
  );
}

// Renaming an asset outside _assets/ also updates fref references pointing to it
#[test]
fn will_rename_files_should_update_fref_when_asset_outside_assets_directory_renames() {
  let analysis = setup_with_extra_files(
    CONTENT_WITH_INLINE_ASSET_FREF,
    vec![("icon.svg", "<svg></svg>")],
  );
  let output = get_will_rename_snapshot(&analysis, "icon.svg", "logo.svg");
  assert_eq!(output, r#"EDIT /vault/file.td [3:14-3:24] -> "./logo.svg""#);
}
