//! Collects all document symbols (headings, block IDs, footnotes) in a single AST walk

use crate::db::TypedownDatabase;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{File, Project, ProjectRedNode, Symbol, SymbolKind};
use crate::integrations::export::utils::extract_plain_text;
use crate::syntax::ast::{
  AstNode, MdBlockId, MdFootnoteDefinition, MdHeading, MdLinkReferenceDefinition, SourceFile,
};
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;

pub fn file_document_symbols(db: &TypedownDatabase, project: Project, file: File) -> Vec<Symbol> {
  let root = parse_file(db, project, file)
    .get()
    .value(db)
    .ast
    .node
    .clone();
  let Some(source) = SourceFile::cast(root) else {
    return vec![];
  };
  let Some(body) = source.body() else {
    return vec![];
  };

  let mut symbols = vec![];
  collect_symbols(db, project, file, body.syntax(), &mut symbols);
  symbols
}

fn collect_symbols(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
  symbols: &mut Vec<Symbol>,
) {
  for child in node.children() {
    match child.kind() {
      SyntaxKind::MdHeading => {
        if let Some(heading) = MdHeading::cast(child.clone()) {
          let plain_text: String = heading
            .inline_elements()
            .map(|inline| extract_plain_text(inline.syntax()))
            .collect::<String>()
            .trim()
            .to_string();
          if !plain_text.is_empty() {
            let project_node = ProjectRedNode::new(project, file, child.clone());
            symbols.push(Symbol::new(
              db,
              SymbolKind::DocumentHeading(
                project,
                file,
                project_node,
                plain_text,
                heading.level() as u8,
              ),
            ));
          }
        }
      }
      SyntaxKind::MdLinkReferenceDefinition => {
        if let Some(definition) = MdLinkReferenceDefinition::cast(child.clone())
          && let Some(label) = definition.label()
        {
          let project_node = ProjectRedNode::new(project, file, child.clone());
          symbols.push(Symbol::new(
            db,
            SymbolKind::DocumentReferenceLink(project, file, project_node, label),
          ));
        }
      }
      SyntaxKind::MdBlockId => {
        if let Some(block_id) = MdBlockId::cast(child.clone()) {
          let id = block_id.id();
          if !id.is_empty() {
            let project_node = ProjectRedNode::new(project, file, child.clone());
            symbols.push(Symbol::new(
              db,
              SymbolKind::DocumentBlockId(project, file, project_node, id),
            ));
          }
        }
      }
      SyntaxKind::MdFootnoteDefinition => {
        if let Some(footnote) = MdFootnoteDefinition::cast(child.clone()) {
          let label = footnote.label();
          if !label.is_empty() {
            let project_node = ProjectRedNode::new(project, file, child.clone());
            symbols.push(Symbol::new(
              db,
              SymbolKind::DocumentFootnoteDefinition(project, file, project_node, label),
            ));
          }
        }
      }
      _ => collect_symbols(db, project, file, &child, symbols),
    }
  }
}
