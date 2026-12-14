use std::collections::HashSet;
use std::path::PathBuf;

use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::types::{AssetKind, File, FileHandle, FileMetadata, Project, Symbol, SymbolKind};
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::make_db;
use crate::tests::utils::obj::render_obj;

// asset symbol constructed manually evaluates to a TdBlobObj with the correct format field
#[test]
fn asset_symbol_should_produce_blob_with_format() {
  let mut db = make_db();
  let path = PathBuf::from("/vault/_assets/photo.png");
  let file = File::new(
    &mut db,
    FileHandle::Path(path.clone(), FileMetadata::default()),
  );
  let project = Project::new(
    &mut db,
    PathBuf::from("/vault"),
    [(path, file)].into_iter().collect(),
    None,
  );
  let symbol = Symbol::new(&db, SymbolKind::Asset(AssetKind::Png, project, file));
  let result = evaluate_resource(&db, symbol).get();
  let value_str = match result.value(&db).value.as_ref() {
    Some(obj) => render_obj(&db, obj, &mut HashSet::new(), false),
    None => "none".to_string(),
  };
  let diagnostics_str = format_diagnostics(&result.value(&db).diagnostics, None);
  let output = format!(
    "symbol_kind: asset
value: {value_str}
{diagnostics_str}"
  );
  assert_eq!(
    output,
    r#"symbol_kind: asset
value: blob(format="png")
(no diagnostics)"#
  );
}
