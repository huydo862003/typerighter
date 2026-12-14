use typedown_incremental::{query_derived, query_interned};

use crate::db::TypedownDatabase;
use crate::db::types::{AssetKind, File, Project, Symbol, SymbolKind};
use crate::db::utils::is_typ_file;

#[query_interned(TypedownDatabase)]
pub struct MaybeSymbol {
  pub value: Option<Symbol>,
}

#[query_derived(TypedownDatabase)]
pub fn file_symbol<'db>(db: &'db TypedownDatabase, project: Project, file: File) -> MaybeSymbol {
  let path = file.value(db).handle.path().cloned().unwrap_or_default();
  let is_schema_file = is_typ_file(&path);

  let extension = path
    .extension()
    .and_then(|extension| extension.to_str())
    .unwrap_or_default();

  let kind = if let Some(asset_kind) = AssetKind::from_extension(extension) {
    SymbolKind::Asset(asset_kind, project, file)
  } else if is_schema_file {
    SymbolKind::UserDefinedSchema(project, file)
  } else {
    SymbolKind::UserDefinedResource(project, file)
  };

  MaybeSymbol::new(db, Some(Symbol::new(db, kind)))
}
