//! Queries that collect per-file document symbols: headings and block IDs

use typedown_incremental::QueryDatabase;
use typedown_macros::query_derived;

use crate::db::TypedownDatabase;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{File, Project, ProjectRedNode, Symbol, SymbolKind};
use crate::integrations::export::utils::extract_plain_text;
use crate::syntax::ast::{AstNode, MdBlockElement, MdBlockId, MdHeading, MdNode, SourceFile};
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;

/// All heading symbols in a file, in document order
#[query_derived]
pub struct FileHeadings<'db> {
  pub symbols: Vec<Symbol>,
}

#[query_derived]
pub fn file_headings<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  file: File,
) -> FileHeadings<'db> {
  let root = parse_file(db, project, file).ast(db).node.clone();
  let Some(source) = SourceFile::cast(root) else {
    return FileHeadings::new(db, vec![]);
  };
  let Some(body) = source.body() else {
    return FileHeadings::new(db, vec![]);
  };
  let mut symbols = vec![];
  for block in body.block_elements() {
    collect_headings_in_block(db, project, file, block, &mut symbols);
  }
  FileHeadings::new(db, symbols)
}

fn collect_headings_in_block(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  block: MdBlockElement,
  symbols: &mut Vec<Symbol>,
) {
  match block {
    MdBlockElement::MdHeading(heading) => {
      register_heading(db, project, file, &heading, symbols);
    }
    MdBlockElement::MdBlockquote(blockquote) => {
      for inner in blockquote.block_elements() {
        collect_headings_in_block(db, project, file, inner, symbols);
      }
    }
    MdBlockElement::MdBulletList(list) => {
      for item in list.items() {
        for inner in item.block_elements() {
          collect_headings_in_block(db, project, file, inner, symbols);
        }
      }
    }
    MdBlockElement::MdOrderedList(list) => {
      for item in list.items() {
        for inner in item.block_elements() {
          collect_headings_in_block(db, project, file, inner, symbols);
        }
      }
    }
    MdBlockElement::MdContainerBlock(container) => {
      for node in container.value() {
        if let MdNode::MdHeading(heading) = node {
          register_heading(db, project, file, &heading, symbols);
        }
      }
    }
    _ => {}
  }
}

fn register_heading(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  heading: &MdHeading,
  symbols: &mut Vec<Symbol>,
) {
  let plain_text: String = heading
    .inline_elements()
    .map(|inline| extract_plain_text(inline.syntax()))
    .collect::<String>()
    .trim()
    .to_string();
  if plain_text.is_empty() {
    return;
  }
  let project_node = ProjectRedNode::new(project, file, heading.syntax().clone());
  let symbol = Symbol::new(
    db,
    SymbolKind::DocumentHeading(
      project,
      file,
      project_node,
      plain_text,
      heading.level() as u8,
    ),
  );
  symbols.push(symbol);
}

/// All block ID symbols in a file, in document order
#[query_derived]
pub struct FileBlockIds<'db> {
  pub symbols: Vec<Symbol>,
}

#[query_derived]
pub fn file_block_ids<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  file: File,
) -> FileBlockIds<'db> {
  let root = parse_file(db, project, file).ast(db).node.clone();
  let Some(source) = SourceFile::cast(root) else {
    return FileBlockIds::new(db, vec![]);
  };
  let Some(body) = source.body() else {
    return FileBlockIds::new(db, vec![]);
  };
  let mut symbols = vec![];
  collect_block_ids_in_node(db, project, file, body.syntax(), &mut symbols);
  FileBlockIds::new(db, symbols)
}

fn collect_block_ids_in_node(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
  symbols: &mut Vec<Symbol>,
) {
  for child in node.children() {
    if child.kind() == SyntaxKind::MdBlockId {
      if let Some(block_id) = MdBlockId::cast(child.clone()) {
        let id = block_id.id();
        if !id.is_empty() {
          let project_node = ProjectRedNode::new(project, file, child.clone());
          let symbol = Symbol::new(
            db,
            SymbolKind::DocumentBlockId(project, file, project_node, id),
          );
          symbols.push(symbol);
        }
      }
    } else {
      collect_block_ids_in_node(db, project, file, &child, symbols);
    }
  }
}
