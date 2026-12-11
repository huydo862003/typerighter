use lsp_types::Location;
use serde::{Deserialize, Serialize};
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::resolution_index::{ReferenceKind, references};
use typedown_lang::db::types::SymbolKind;
use typedown_lang::syntax::ast::AstNode;

use crate::core::analysis::Analysis;
use crate::core::utils::position::get_node_trimmed_range;
use crate::core::utils::uri::{path_to_uri, uri_to_path};
use crate::lsp::service::utils::symbol::get_string_content_node;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BacklinksArgs {
  pub uri: String,
}

/// Find all files that reference the given file via fref, _type, or markdown links
pub fn execute(analysis: &Analysis, args: BacklinksArgs) -> Vec<Location> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let target_uri: lsp_types::Uri = match args.uri.parse() {
    Ok(uri) => uri,
    Err(_) => return vec![],
  };

  let target_path = match uri_to_path(&target_uri) {
    Some(path) => path,
    None => return vec![],
  };

  let target_file = match project.value(db).files.clone().get(&target_path) {
    Some(file) => *file,
    None => return vec![],
  };

  let symbol = match file_symbol(db, project, target_file).value(db).value {
    Some(symbol) => symbol,
    None => return vec![],
  };

  // Skip builtin symbols
  if matches!(
    symbol.value(db).kind,
    SymbolKind::BuiltinSchema(_) | SymbolKind::BuiltinMacro(_)
  ) {
    return vec![];
  }

  let refs = references(db, project, symbol);
  let mut locations: Vec<Location> = refs
    .into_iter()
    .filter_map(|reference| {
      let reference_path = reference.node.file.value(db).handle.clone().path()?.clone();
      // Skip self-references
      if reference_path == target_path {
        return None;
      }
      let reference_rope = analysis.file_rope(&reference_path)?;

      let range = match reference.kind {
        ReferenceKind::Fref => {
          // Point to the fref path string content
          let call = typedown_lang::syntax::ast::CallExpr::cast(reference.node.node.clone())?;
          let first_arg = call.args().into_iter().next()?;
          let content = get_string_content_node(first_arg.syntax())?;
          get_node_trimmed_range(&reference_rope, &content)
        }
        _ => get_node_trimmed_range(&reference_rope, &reference.node.node),
      };

      let scheme = analysis
        .scheme_map
        .get(&reference_path)
        .map(String::as_str)
        .unwrap_or("file");
      Some(Location {
        uri: path_to_uri(&reference_path, scheme),
        range,
      })
    })
    .collect();

  // Deduplicate by file (keep first occurrence per file)
  locations.sort_by(|first, second| first.uri.as_str().cmp(second.uri.as_str()));
  locations.dedup_by(|second, first| first.uri == second.uri);

  locations
}

#[cfg(test)]
mod tests;
