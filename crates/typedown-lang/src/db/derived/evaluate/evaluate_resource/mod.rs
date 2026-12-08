//! Evaluate a resource file into typed objects

use std::collections::BTreeMap;

use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{
  ResourceResult, Symbol, SymbolKind, TdBlobObj, TdObjEnum, TdProductObj, TdProductTyp, TdSchemaObj,
};
use crate::db::utils::is_schemaless_file;
use typedown_incremental::QueryDatabase;

use crate::db::derived::name_resolver::scope::get_file_runtime_scope;

#[query_derived(no_hash)]
pub fn evaluate_resource<'db>(db: &'db TypedownDatabase, symbol: Symbol) -> ResourceResult<'db> {
  if let SymbolKind::Asset(asset_kind, _project, file) = symbol.kind(db) {
    let blob = TdBlobObj::new(db, asset_kind, file);
    return ResourceResult::new(db, Some(blob.into()), vec![]);
  }

  let (project, file) = match symbol.kind(db) {
    SymbolKind::UserDefinedResource(project, file) => (project, file),
    _ => return ResourceResult::new(db, None, vec![]),
  };

  let parse_result = parse_file(db, project, file);
  let root_node = parse_result.ast(db);
  let mut diagnostics = parse_result.diagnostics(db).to_vec();

  let file_scope = get_file_runtime_scope(db, project, file);
  let node_result = evaluate_node(db, root_node, file_scope);
  diagnostics.extend(node_result.diagnostics(db).iter().cloned());

  let is_schemaless = is_schemaless_file(db, project, file);

  // Stamp the file symbol so serialization can detect fref origins
  let value = match node_result.value(db) {
    Some(TdObjEnum::TdSchemaObj(obj)) => Some(
      TdSchemaObj::new(
        db,
        obj.schema(db),
        project,
        Some(symbol),
        obj.builtins(db),
        obj.fields(db),
      )
      .into(),
    ),
    Some(TdObjEnum::TdProductObj(obj)) => {
      let file_symbol = if is_schemaless { Some(symbol) } else { None };
      Some(
        TdProductObj::new(
          db,
          obj.product_typ(db),
          file_symbol,
          obj.builtins(db),
          obj.fields(db),
        )
        .into(),
      )
    }
    // Explicit null frontmatter produces no object
    Some(TdObjEnum::TdNullObj(_)) => None,
    // Schemaless files with no type produce a DictObj, convert to ProductObj
    Some(TdObjEnum::TdDictObj(dict)) if is_schemaless => {
      let mut builtins = BTreeMap::new();
      let mut fields = BTreeMap::new();
      for (key, value) in dict.entries(db) {
        if key.starts_with('_') {
          builtins.insert(key, value);
        } else {
          fields.insert(key, value);
        }
      }
      Some(
        TdProductObj::new(
          db,
          TdProductTyp::new(db, None, BTreeMap::new()).into(),
          Some(symbol),
          builtins,
          fields,
        )
        .into(),
      )
    }
    other => other,
  };

  ResourceResult::new(db, value, diagnostics)
}

#[cfg(test)]
mod tests;
