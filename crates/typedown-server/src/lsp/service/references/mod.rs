use crate::core::analysis::Analysis;
use crate::core::utils::position::{get_node_trimmed_range, lsp_position_to_byte_offset};
use crate::core::utils::uri::{path_to_uri, uri_to_path};
use crate::lsp::service::utils::symbol::{
  CursorSymbol, find_symbol_at_cursor, get_string_content_node, symbol_file_path,
};
use lsp_types::{Location, Range, ReferenceParams};
use ropey::Rope;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::referee::referee;
use typedown_lang::db::derived::name_resolver::resolution_index::{ReferenceKind, references};
use typedown_lang::db::types::{File, Project, ProjectRedNode, Symbol, SymbolKind};
use typedown_lang::syntax::ast::{AstNode, CallExpr, MdLink, MdMedia};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;

pub fn find_references(analysis: &Analysis, params: ReferenceParams) -> Option<Vec<Location>> {
  let db = &analysis.db;
  let project = analysis.project;
  let include_declaration = params.context.include_declaration;

  let uri = &params.text_document_position.text_document.uri;
  let path = uri_to_path(uri)?;
  let rope = analysis.file_rope(&path)?;

  let offset = lsp_position_to_byte_offset(&rope, params.text_document_position.position)?;
  let file = *project.files(db).get(&path)?;

  // resolve the symbol the cursor is pointing at, either fref or ident
  let symbol = resolve_symbol(db, project, file, offset).filter(|symbol| {
    // builtin symbols (schema, fref macro) have no user references, treat as unresolved
    !matches!(
      symbol.kind(db),
      SymbolKind::BuiltinSchema(_) | SymbolKind::BuiltinMacro(_)
    )
  })?;

  // collect all project-wide references to the symbol
  let references = references(db, project, symbol);
  let mut locations: Vec<Location> = references
    .into_iter()
    .filter_map(|reference| {
      let reference_path = reference.node.file.handle(db).path()?.clone();
      let reference_rope = analysis.file_rope(&reference_path)?;

      let range = match reference.kind {
        ReferenceKind::Ident => get_node_trimmed_range(&reference_rope, &reference.node.node),
        ReferenceKind::Fref => fref_path_range(db, &reference_rope, &reference.node)
          .unwrap_or_else(|| get_node_trimmed_range(&reference_rope, &reference.node.node)),
        ReferenceKind::MdLink => md_link_url_range(&reference_rope, &reference.node.node)
          .unwrap_or_else(|| get_node_trimmed_range(&reference_rope, &reference.node.node)),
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

  if include_declaration
    && let Some(declaration_location) = declaration_location(analysis, db, symbol)
  {
    locations.push(declaration_location);
  }

  if locations.is_empty() {
    return None;
  }
  locations.sort_by(|first_location, second_location| {
    first_location
      .uri
      .as_str()
      .cmp(second_location.uri.as_str())
      .then_with(|| {
        first_location
          .range
          .start
          .line
          .cmp(&second_location.range.start.line)
      })
      .then_with(|| {
        first_location
          .range
          .start
          .character
          .cmp(&second_location.range.start.character)
      })
  });

  Some(locations)
}

/// Resolve the symbol at the given offset, handling fref and ident reference sites
fn resolve_symbol(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  offset: usize,
) -> Option<Symbol> {
  let rename_symbol = find_symbol_at_cursor(db, project, file, offset)?;
  match &rename_symbol {
    CursorSymbol::MdLinkUrl { target_file, .. } => file_symbol(db, project, *target_file).value(db),
    _ => {
      let syntax = match &rename_symbol {
        CursorSymbol::Fref { call_node } => call_node.syntax().clone(),
        CursorSymbol::Identifier { ident_node } => ident_node.syntax().clone(),
        CursorSymbol::MdLinkUrl { .. } => unreachable!(),
      };
      referee(db, ProjectRedNode::new(project, file, syntax)).value(db)
    }
  }
}

/// Build the declaration Location for a symbol, pointing to the top of its backing file
fn declaration_location(
  analysis: &Analysis,
  db: &TypedownDatabase,
  symbol: Symbol,
) -> Option<Location> {
  let declaration_path = symbol_file_path(db, symbol)?;
  let scheme = analysis
    .scheme_map
    .get(&declaration_path)
    .map(String::as_str)
    .unwrap_or("file");
  Some(Location {
    uri: path_to_uri(&declaration_path, scheme),
    range: Range::default(),
  })
}

/// For a fref call node, return the range of the path string content
fn fref_path_range(
  _db: &TypedownDatabase,
  rope: &Rope,
  project_node: &ProjectRedNode,
) -> Option<Range> {
  let call = CallExpr::cast(project_node.node.clone())?;
  let first_arg = call.args().into_iter().next()?;
  let arg_node = first_arg.syntax().clone();
  // interpolated fref arguments have no single text node, fall back to full call
  if arg_node
    .children()
    .any(|child| child.kind() == SyntaxKind::InterpFragment)
  {
    return None;
  }
  let content = get_string_content_node(&arg_node)?;
  Some(get_node_trimmed_range(rope, &content))
}

/// For a markdown link/media node, return the range of the URL text
fn md_link_url_range(rope: &Rope, node: &RedNode) -> Option<Range> {
  let url_node = if let Some(link) = MdLink::cast(node.clone()) {
    link.url()?.syntax().clone()
  } else {
    let media = MdMedia::cast(node.clone())?;
    media.url()?.syntax().clone()
  };
  Some(get_node_trimmed_range(rope, &url_node))
}

#[cfg(test)]
mod tests;
