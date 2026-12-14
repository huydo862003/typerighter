use std::collections::HashMap;
use std::path::PathBuf;

use lsp_types::{Location, Range};
use serde::{Deserialize, Serialize};
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::resolution_index::resolution_index;
use typedown_lang::db::types::SymbolKind;

use crate::core::analysis::Analysis;
use crate::core::utils::uri::{path_to_uri, uri_to_path};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForwardLinksArgs {
  pub uri: String,
}

/// Find all files that the given file references via fref, _type, or markdown links
pub fn execute(analysis: &Analysis, args: ForwardLinksArgs) -> Vec<Location> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let source_uri: lsp_types::Uri = match args.uri.parse() {
    Ok(uri) => uri,
    Err(_) => return vec![],
  };

  let source_path = match uri_to_path(&source_uri) {
    Some(path) => path,
    None => return vec![],
  };

  let source_file = match project.value(db).files.get(&source_path) {
    Some(file) => *file,
    None => return vec![],
  };

  let def_id_to_path: HashMap<String, PathBuf> = project
    .value(db)
    .files
    .clone()
    .iter()
    .filter_map(|(path, file)| {
      let symbol = file_symbol(db, project, *file).get().value(db).value?;
      if matches!(
        symbol.value(db).kind,
        SymbolKind::BuiltinSchema(_) | SymbolKind::BuiltinMacro(_)
      ) {
        return None;
      }
      Some((symbol.definition_id(db).to_string(), path.clone()))
    })
    .collect();

  let index = resolution_index(db, project, source_file).get();
  let mut locations: Vec<Location> = index
    .definition_ids(db)
    .into_iter()
    .filter_map(|def_id| {
      let target_path = def_id_to_path.get(&def_id)?;
      if *target_path == source_path {
        return None;
      }
      let scheme = analysis
        .scheme_map
        .get(target_path)
        .map(String::as_str)
        .unwrap_or("file");
      Some(Location {
        uri: path_to_uri(target_path, scheme),
        range: Range::default(),
      })
    })
    .collect();

  locations.sort_by(|first, second| first.uri.as_str().cmp(second.uri.as_str()));
  locations.dedup_by(|second, first| first.uri == second.uri);

  locations
}

#[cfg(test)]
mod tests;
