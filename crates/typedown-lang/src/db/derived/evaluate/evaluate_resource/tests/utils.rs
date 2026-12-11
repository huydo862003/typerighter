//! evaluate_resource test helpers

use std::collections::HashSet;
use std::path::PathBuf;

use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::types::{
  AssetKind, File, FileHandle, FileMetadata, Project, Symbol, SymbolKind, TdObjEnum,
};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::tests::utils::diagnostic::render_diagnostics_section;
use crate::tests::utils::fixture::make_blob_obj;
use crate::tests::utils::obj::render_obj;

fn format_symbol_kind(db: &TypedownDatabase, symbol: Symbol) -> &'static str {
  let kind = symbol.value(db).kind.clone();
  if kind.is_asset() {
    "asset"
  } else if kind.is_resource() {
    "resource"
  } else if matches!(kind, SymbolKind::UserDefinedSchema(..)) {
    "schema"
  } else {
    "other"
  }
}

pub(crate) fn render_asset_symbol(path_str: &str, kind: AssetKind) -> String {
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let path = PathBuf::from(path_str);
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
  let symbol = Symbol::new(&db, SymbolKind::Asset(kind, project, file));
  let symbol_kind = format_symbol_kind(&db, symbol);
  let result = evaluate_resource(&db, symbol);
  let value_str = match result.value(&db).value.clone() {
    Some(obj) => render_obj(&db, &obj, &mut HashSet::new(), false),
    None => "none".to_string(),
  };
  let diagnostics_str = render_diagnostics_section(&result.value(&db).diagnostics.clone());
  format!("symbol_kind: {symbol_kind}\nvalue: {value_str}\n{diagnostics_str}")
}

pub(crate) fn render_blob_formats(kinds: &[AssetKind]) -> String {
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let file = File::new(
    &mut db,
    FileHandle::Path(PathBuf::from("/dummy"), FileMetadata::default()),
  );
  kinds
    .iter()
    .map(|kind| {
      let blob = TdObjEnum::from(make_blob_obj(&db, *kind, file));
      format!(
        "{kind:?} -> {}",
        render_obj(&db, &blob, &mut HashSet::new(), false)
      )
    })
    .collect::<Vec<_>>()
    .join("\n")
}
