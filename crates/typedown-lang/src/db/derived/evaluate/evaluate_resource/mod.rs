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

use crate::db::derived::name_resolver::scope::get_file_runtime_scope;

#[query_derived(TypedownDatabase)]
pub fn evaluate_resource<'db>(db: &'db TypedownDatabase, symbol: Symbol) -> ResourceResult<'db> {
  if let SymbolKind::Asset(asset_kind, _project, file) = symbol.value(db).kind.clone() {
    let blob = TdBlobObj::new(db, asset_kind, file);
    return ResourceResult::new(db, Some(blob.into()), vec![]);
  }

  let (project, file) = match symbol.value(db).kind.clone() {
    SymbolKind::UserDefinedResource(project, file) => (project, file),
    _ => return ResourceResult::new(db, None, vec![]),
  };

  let parse_result = parse_file(db, project, file).get();
  let root_node = parse_result.value(db).ast.clone();
  let mut diagnostics = parse_result.value(db).diagnostics.to_vec();

  let file_scope = get_file_runtime_scope(db, project, file).get();
  let node_result = evaluate_node(db, root_node, file_scope).get();
  diagnostics.extend(node_result.value(db).diagnostics.iter().cloned());

  let is_schemaless = is_schemaless_file(db, project, file);

  // Stamp the file symbol so serialization can detect fref origins
  let value = match node_result.value(db).value.clone() {
    Some(TdObjEnum::TdSchemaObj(obj)) => {
      let obj_value = obj.value(db);
      Some(
        TdSchemaObj::new(
          db,
          obj_value.schema.clone(),
          project,
          Some(symbol),
          obj_value.builtins.clone(),
          obj_value.fields.clone(),
        )
        .into(),
      )
    }
    Some(TdObjEnum::TdProductObj(obj)) => {
      let file_symbol = if is_schemaless { Some(symbol) } else { None };
      let obj_value = obj.value(db);
      Some(
        TdProductObj::new(
          db,
          obj_value.product_typ.clone(),
          file_symbol,
          obj_value.builtins.clone(),
          obj_value.fields.clone(),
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
      for (key, entry) in &dict.value(db).entries {
        if key.as_str().starts_with('_') {
          builtins.insert(key.clone(), entry.clone());
        } else {
          fields.insert(key.clone(), entry.clone());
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
