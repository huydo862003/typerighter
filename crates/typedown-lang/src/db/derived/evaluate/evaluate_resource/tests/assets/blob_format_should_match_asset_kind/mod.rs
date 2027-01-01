use std::path::PathBuf;
use typedown_types::HashSet;

use crate::db::types::{AssetKind, File, FileHandle, FileMetadata};
use crate::tests::utils::fixture::{make_blob_obj, make_db};
use crate::tests::utils::obj::render_obj;

// each AssetKind produces the correct format string in the blob object
#[test]
fn blob_format_should_match_asset_kind() {
  let kinds = [
    AssetKind::Pdf,
    AssetKind::Svg,
    AssetKind::Png,
    AssetKind::Jpg,
    AssetKind::Webp,
    AssetKind::UnknownBinary,
  ];
  let mut db = make_db();
  let file = File::new(
    &mut db,
    FileHandle::Path(PathBuf::from("/dummy"), FileMetadata::default()),
  );
  let output = kinds
    .iter()
    .map(|kind| {
      let obj = make_blob_obj(&db, *kind, file);
      format!(
        "{kind:?} -> {}",
        render_obj(&db, &obj.into(), &mut HashSet::default(), false)
      )
    })
    .collect::<Vec<_>>()
    .join("\n");
  assert_eq!(
    output,
    r#"Pdf -> blob(format="pdf")
Svg -> blob(format="svg")
Png -> blob(format="png")
Jpg -> blob(format="jpg")
Webp -> blob(format="webp")
UnknownBinary -> blob(format="unknown")"#
  );
}
