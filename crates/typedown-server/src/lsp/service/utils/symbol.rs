//! Shared utilities for locating and resolving symbols at the cursor position

use std::path::PathBuf;
use typedown_types::istr::IStr;

use lsp_types::Range;
use ropey::Rope;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::evaluate::evaluate_resource::evaluate_resource;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_document_symbols::file_document_symbols;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::types::{File, Project, Symbol, SymbolKind, TdRuntimeObj};
use typedown_lang::db::utils::{is_external_url, resolve_md_link_path};
use typedown_lang::syntax::ast::{
  AstNode, CallExpr, IdentLit, MdBlockId, MdHeading, MdLink, MdMedia,
};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;

use crate::core::utils::ast::{containing_fref_expr, find_ancestor, node_at_offset};
use crate::core::utils::position::byte_offset_to_lsp_position;

/// The kind of symbol reference found at the cursor position
pub enum CursorSymbol {
  Fref {
    call_node: CallExpr,
  },
  Identifier {
    ident_node: IdentLit,
  },
  /// Cursor is on a URL inside [text](url) or ![alt](url) that points to a vault file
  MdLinkUrl {
    url_node: RedNode,
    target_file: File,
  },
}

impl CursorSymbol {
  /// Return the LSP range of the referenceable span at the cursor
  pub fn get_range(&self, rope: &Rope) -> Range {
    let (offset, len) = match self {
      CursorSymbol::Fref { call_node } => {
        let arg = call_node.arg(0).expect("fref must have an argument");
        let content =
          get_string_content_node(arg.syntax()).expect("fref argument must be a string literal");
        content.trimmed_range()
      }
      CursorSymbol::Identifier { ident_node } => ident_node.syntax().trimmed_range(),
      CursorSymbol::MdLinkUrl { url_node, .. } => url_node.trimmed_range(),
    };
    Range {
      start: byte_offset_to_lsp_position(rope, offset),
      end: byte_offset_to_lsp_position(rope, offset + len),
    }
  }
}

/// Find the fref or ident symbol reference at a given offset in a file
pub fn find_symbol_at_cursor(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  offset: usize,
) -> Option<CursorSymbol> {
  let root = parse_file(db, project, file)
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let node = node_at_offset(root, offset)?;

  if let Some(call_expr) = containing_fref_expr(&node) {
    // reject interpolated fref arguments, no single symbol to resolve
    let arg = call_expr.arg(0)?;
    if arg
      .syntax()
      .children()
      .any(|child| child.kind() == SyntaxKind::InterpFragment)
    {
      return None;
    }
    return Some(CursorSymbol::Fref {
      call_node: call_expr,
    });
  }

  // Check if cursor is on a markdown link/media URL that points to a vault file
  if let Some(cursor_symbol) = find_md_link_url_symbol(db, project, file, &node) {
    return Some(cursor_symbol);
  }

  find_ancestor(&node, SyntaxKind::IdentLit)
    .and_then(IdentLit::cast)
    .map(|ident_node| CursorSymbol::Identifier { ident_node })
}

/// Check if the cursor is inside the URL part of a [text](url) or ![alt](url) and the URL resolves to a vault file
fn find_md_link_url_symbol(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
) -> Option<CursorSymbol> {
  // Find enclosing MdLink or MdMedia
  let (url_text, url_node) = if let Some(link_node) = find_ancestor(node, SyntaxKind::MdLink) {
    let link = MdLink::cast(link_node)?;
    let url = link.url()?;
    (url.value(), url.syntax().clone())
  } else {
    let media_node = find_ancestor(node, SyntaxKind::MdMedia)?;
    let media = MdMedia::cast(media_node)?;
    let url = media.url()?;
    (url.value(), url.syntax().clone())
  };

  // Check that the cursor is actually inside the URL node, not the alt/text part
  let (url_start, url_length) = url_node.trimmed_range();
  let (node_start, _) = node.trimmed_range();
  if node_start < url_start || node_start >= url_start + url_length {
    return None;
  }

  // Skip external URLs and anchors
  if is_external_url(url_text.as_str()) || url_text.as_str().starts_with('#') {
    return None;
  }

  // Resolve to vault file path
  let config = get_vault_config(db, project);
  let root_dir = config.value(db).root_dir.clone();
  let base_path = config.value(db).base_path.clone();
  let file_dir = file
    .value(db)
    .handle
    .clone()
    .path()?
    .parent()?
    .to_path_buf();
  let target_path = resolve_md_link_path(url_text.as_str(), &file_dir, &root_dir, &base_path);

  let target_file = project.value(db).files.clone().get(&target_path).copied()?;
  Some(CursorSymbol::MdLinkUrl {
    url_node,
    target_file,
  })
}

/// Find the `DocumentHeading` symbol at `offset` if the cursor is inside a heading.
pub fn find_heading_symbol_at_offset(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  offset: usize,
) -> Option<Symbol> {
  let root = parse_file(db, project, file)
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let node = node_at_offset(root, offset.saturating_sub(1))?;
  let heading_node = find_ancestor(&node, SyntaxKind::MdHeading)?;
  MdHeading::cast(heading_node.clone())?;
  let heading_start = heading_node.start_offset();
  file_document_symbols(db, project, file)
    .iter()
    .find(|symbol| {
      matches!(symbol.value(db).kind.clone(), SymbolKind::DocumentHeading(_, _, ref node, _, _) if node.node.start_offset() == heading_start)
    })
    .copied()
}

/// Find the `DocumentBlockId` symbol at `offset` if the cursor is on a block ID.
pub fn find_block_id_symbol_at_offset(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  offset: usize,
) -> Option<Symbol> {
  let root = parse_file(db, project, file)
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let node = node_at_offset(root, offset.saturating_sub(1))?;
  let block_id_node = if node.kind() == SyntaxKind::MdBlockId {
    node
  } else {
    find_ancestor(&node, SyntaxKind::MdBlockId)?
  };
  MdBlockId::cast(block_id_node.clone())?;
  let block_id_start = block_id_node.start_offset();
  file_document_symbols(db, project, file)
    .iter()
    .find(|symbol| {
      matches!(symbol.value(db).kind.clone(), SymbolKind::DocumentBlockId(_, _, ref node, _) if node.node.start_offset() == block_id_start)
    })
    .copied()
}

/// Get the file path backing a user-defined symbol
pub fn symbol_file_path(db: &TypedownDatabase, symbol: Symbol) -> Option<PathBuf> {
  match symbol.value(db).kind.clone() {
    SymbolKind::UserDefinedSchema(_, file)
    | SymbolKind::UserDefinedResource(_, file)
    | SymbolKind::Asset(_, _, file) => file.value(db).handle.clone().path().cloned(),
    _ => None,
  }
}

/// Find the string content node inside a StrLit
pub fn get_string_content_node(string_lit: &RedNode) -> Option<RedNode> {
  string_lit.children().find(|child| {
    matches!(
      child.kind(),
      SyntaxKind::DqStrContent | SyntaxKind::SqStrContent
    )
  })
}

// Get the _label string from a resource symbol
pub fn get_resource_label(db: &TypedownDatabase, symbol: Symbol) -> Option<String> {
  let obj = evaluate_resource(db, symbol).value(db).value.clone()?;
  let field = obj.get_builtin_field(db, IStr::constant_builtin_label())?;
  // _label is typed string | null, but the value may be coerced to a date/time obj
  // (e.g. "2026-11-19"), so fall back to to_display_string to avoid losing the label
  if let Some(string_obj) = field.as_td_string_obj() {
    Some(string_obj.value(db).value.as_str().to_string())
  } else {
    Some(field.to_display_string(db))
  }
}
