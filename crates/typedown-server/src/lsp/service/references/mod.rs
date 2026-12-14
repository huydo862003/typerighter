use crate::core::analysis::Analysis;
use crate::core::utils::ast::{find_ancestor, node_at_offset};
use crate::core::utils::position::{get_node_trimmed_range, lsp_position_to_byte_offset};
use crate::core::utils::uri::{path_to_uri, uri_to_path};
use crate::lsp::service::utils::symbol::{
  CursorSymbol, find_block_id_symbol_at_offset, find_heading_symbol_at_offset,
  find_symbol_at_cursor, get_string_content_node, symbol_file_path,
};
use lsp_types::{Location, Range, ReferenceParams};
use ropey::Rope;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::referee::referee;
use typedown_lang::db::derived::name_resolver::resolution_index::{ReferenceKind, references};
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::types::{File, Project, ProjectRedNode, Symbol, SymbolKind};
use typedown_lang::syntax::ast::{AstNode, CallExpr, MdLink, MdMedia, MdWikiLink};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;

pub fn find_references(analysis: &Analysis, params: ReferenceParams) -> Option<Vec<Location>> {
  let db = analysis.db.as_ref();
  let project = analysis.project;
  let include_declaration = params.context.include_declaration;

  let uri = &params.text_document_position.text_document.uri;
  let path = uri_to_path(uri)?;
  let rope = analysis.file_rope(&path)?;

  let offset = lsp_position_to_byte_offset(&rope, params.text_document_position.position)?;
  let file = *project.value(db).files.clone().get(&path)?;

  // resolve the symbol the cursor is pointing at
  let symbol = resolve_symbol(db, project, file, offset).filter(|symbol| {
    // builtin symbols (schema, fref macro) have no user references, treat as unresolved
    !matches!(
      symbol.value(db).kind.clone(),
      SymbolKind::BuiltinSchema(_) | SymbolKind::BuiltinMacro(_)
    )
  })?;

  // collect all project-wide references to the symbol
  let references = references(db, project, symbol);
  let mut locations: Vec<Location> = references
    .into_iter()
    .filter_map(|reference| {
      let reference_path = reference.node.file.value(db).handle.clone().path()?.clone();
      let reference_rope = analysis.file_rope(&reference_path)?;

      let range = match reference.kind {
        ReferenceKind::Ident => get_node_trimmed_range(&reference_rope, &reference.node.node),
        ReferenceKind::Fref => fref_path_range(db, &reference_rope, &reference.node)
          .unwrap_or_else(|| get_node_trimmed_range(&reference_rope, &reference.node.node)),
        ReferenceKind::MdLink => md_link_url_range(&reference_rope, &reference.node.node)
          .unwrap_or_else(|| get_node_trimmed_range(&reference_rope, &reference.node.node)),
        ReferenceKind::WikiLink | ReferenceKind::FootnoteRef => {
          get_node_trimmed_range(&reference_rope, &reference.node.node)
        }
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

/// Resolve the symbol at the given offset, handling fref, ident, wiki link, heading, and block ID
fn resolve_symbol(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  offset: usize,
) -> Option<Symbol> {
  // Wiki link: [[Note]], [[Note#Heading]], [[Note#^blockid]], [[#Heading]]
  if let Some(symbol) = resolve_wiki_link_symbol(db, project, file, offset) {
    return Some(symbol);
  }

  // Cursor on a heading or block ID definition
  if let Some(symbol) = find_heading_symbol_at_offset(db, project, file, offset) {
    return Some(symbol);
  }
  if let Some(symbol) = find_block_id_symbol_at_offset(db, project, file, offset) {
    return Some(symbol);
  }

  let rename_symbol = find_symbol_at_cursor(db, project, file, offset)?;
  match &rename_symbol {
    CursorSymbol::MdLinkUrl { target_file, .. } => {
      file_symbol(db, project, *target_file).get().value(db).value
    }
    _ => {
      let syntax = match &rename_symbol {
        CursorSymbol::Fref { call_node } => call_node.syntax().clone(),
        CursorSymbol::Identifier { ident_node } => ident_node.syntax().clone(),
        CursorSymbol::MdLinkUrl { .. } => unreachable!(),
      };
      referee(db, ProjectRedNode::new(project, file, syntax))
        .get()
        .value(db)
        .value
    }
  }
}

/// Resolve the wiki link symbol at a cursor offset (note file symbol, heading, or block ID)
fn resolve_wiki_link_symbol(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  offset: usize,
) -> Option<Symbol> {
  let root = parse_file(db, project, file)
    .get()
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let node = node_at_offset(root, offset.saturating_sub(1))?;
  let wiki_link_node = find_ancestor(&node, SyntaxKind::MdWikiLink)?;
  MdWikiLink::cast(wiki_link_node.clone())?;
  referee(db, ProjectRedNode::new(project, file, wiki_link_node))
    .get()
    .value(db)
    .value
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
