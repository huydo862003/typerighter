use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lsp_types::{
  DocumentChangeOperation, DocumentChanges, OneOf, OptionalVersionedTextDocumentIdentifier, Range,
  RenameFile, ResourceOp, TextDocumentEdit, TextEdit, Uri, WorkspaceEdit,
};
use ropey::Rope;
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::name_resolver::resolution_index::{Reference, ReferenceKind};
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::types::{File, Project, Symbol};
use typedown_lang::syntax::ast::{
  AstNode, CallExpr, MdBlockId, MdFootnoteRef, MdHeading, MdLink, MdMedia, MdWikiLink,
};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;

use crate::core::utils::ast::{find_ancestor, node_at_offset};
use crate::core::utils::position::byte_offset_to_lsp_position;
use typedown_types::path::normalize_path;

use crate::core::analysis::Analysis;
use crate::core::utils::position::get_node_trimmed_range;
use crate::core::utils::uri::path_to_uri;
use crate::lsp::service::utils::symbol::{
  find_block_id_symbol_at_offset, find_heading_symbol_at_offset, get_string_content_node,
};

/// Build text edits for all references to a symbol
pub fn collect_reference_edits(
  analysis: &Analysis,
  references: &[Reference],
  new_stem: &str,
  new_absolute: &Path,
  root_dir: &Path,
) -> BTreeMap<PathBuf, Vec<TextEdit>> {
  let db = analysis.db.as_ref();
  let mut edits: BTreeMap<PathBuf, Vec<TextEdit>> = BTreeMap::new();

  for reference in references {
    let Some(ref_path) = reference.node.file.value(db).handle.clone().path().cloned() else {
      continue;
    };
    let Some(ref_rope) = analysis.file_rope(&ref_path) else {
      continue;
    };

    let text_edit = match reference.kind {
      // Ident references get replaced with `new_stem`
      ReferenceKind::Ident => TextEdit {
        range: get_node_trimmed_range(&ref_rope, &reference.node.node),
        new_text: new_stem.to_string(),
      },
      // Fref references get their path argument replaced with the new relative path
      ReferenceKind::Fref => {
        let Some(call) = CallExpr::cast(reference.node.node.clone()) else {
          continue;
        };
        let Some(arg) = call.args().into_iter().next() else {
          continue;
        };
        let arg_node = arg.syntax().clone();
        // Skip interpolated string arguments
        if arg_node
          .children()
          .any(|child| child.kind() == SyntaxKind::InterpFragment)
        {
          continue;
        }
        let Some(content) = get_string_content_node(&arg_node) else {
          continue;
        };
        let Some(new_relative) = new_absolute.strip_prefix(root_dir).ok() else {
          continue;
        };
        let normalized = normalize_path(new_relative);
        let new_text = if normalized.starts_with('/')
          || normalized.starts_with("./")
          || normalized.starts_with("../")
        {
          normalized
        } else {
          format!("./{normalized}")
        };
        TextEdit {
          range: get_node_trimmed_range(&ref_rope, &content),
          new_text,
        }
      }
      // Wiki link: replace note name part with the new file stem
      ReferenceKind::WikiLink => {
        let Some(wiki_link) = MdWikiLink::cast(reference.node.node.clone()) else {
          continue;
        };
        let Some((start, end)) = wiki_link.resource_name_range() else {
          continue;
        };
        let start_position = byte_offset_to_lsp_position(&ref_rope, start);
        let end_position = byte_offset_to_lsp_position(&ref_rope, end);
        TextEdit {
          range: Range {
            start: start_position,
            end: end_position,
          },
          new_text: new_stem.to_string(),
        }
      }
      // Footnote ref: replace the label inside [^label]
      ReferenceKind::FootnoteRef => {
        let Some(footnote_ref) = MdFootnoteRef::cast(reference.node.node.clone()) else {
          continue;
        };
        let label = footnote_ref.label();
        // Find the label token within the ref node
        let ref_text = reference.node.node.text();
        let label_start = ref_text.as_str().find(label.as_str()).unwrap_or(0);
        let absolute_start = reference.node.node.start_offset() + label_start;
        let absolute_end = absolute_start + label.as_str().len();
        let start_position = byte_offset_to_lsp_position(&ref_rope, absolute_start);
        let end_position = byte_offset_to_lsp_position(&ref_rope, absolute_end);
        TextEdit {
          range: Range {
            start: start_position,
            end: end_position,
          },
          new_text: new_stem.to_string(),
        }
      }
      // Markdown link/media URL references get the URL text replaced
      ReferenceKind::MdLink => {
        let url_node = if let Some(link) = MdLink::cast(reference.node.node.clone()) {
          link.url().map(|text| text.syntax().clone())
        } else if let Some(media) = MdMedia::cast(reference.node.node.clone()) {
          media.url().map(|text| text.syntax().clone())
        } else {
          None
        };
        let Some(url_node) = url_node else {
          continue;
        };
        let Some(new_relative_path) = new_absolute.strip_prefix(root_dir).ok() else {
          continue;
        };
        TextEdit {
          range: get_node_trimmed_range(&ref_rope, &url_node),
          new_text: normalize_path(new_relative_path).to_string(),
        }
      }
    };

    edits.entry(ref_path).or_default().push(text_edit);
  }

  edits
}

/// Assemble text edits and file renames into a WorkspaceEdit
pub fn build_workspace_edit(
  analysis: &Analysis,
  edits_by_path: BTreeMap<PathBuf, Vec<TextEdit>>,
  file_renames: Vec<(PathBuf, PathBuf)>,
) -> Option<WorkspaceEdit> {
  let mut changes: Vec<DocumentChangeOperation> = Vec::new();

  for (file_path, edits) in edits_by_path {
    let scheme = analysis
      .scheme_map
      .get(&file_path)
      .map(|string| string.as_str())
      .unwrap_or("file");
    changes.push(DocumentChangeOperation::Edit(TextDocumentEdit {
      text_document: OptionalVersionedTextDocumentIdentifier {
        uri: path_to_uri(&file_path, scheme),
        version: None,
      },
      edits: edits.into_iter().map(lsp_types::OneOf::Left).collect(),
    }));
  }

  for (old_path, new_path) in &file_renames {
    if old_path == new_path {
      continue;
    }
    let scheme = analysis
      .scheme_map
      .get(old_path)
      .map(|string| string.as_str())
      .unwrap_or("file");
    changes.push(DocumentChangeOperation::Op(ResourceOp::Rename(
      RenameFile {
        old_uri: path_to_uri(old_path, scheme),
        new_uri: path_to_uri(new_path, scheme),
        options: None,
        annotation_id: None,
      },
    )));
  }

  if changes.is_empty() {
    return None;
  }

  // Text edits before file renames
  // The LSP says that it applies edits in order
  changes.sort_by_key(|op| match op {
    DocumentChangeOperation::Edit(_) => 0,
    DocumentChangeOperation::Op(_) => 1,
  });

  Some(WorkspaceEdit {
    changes: None,
    document_changes: Some(DocumentChanges::Operations(changes)),
    change_annotations: None,
  })
}

fn find_reference_link_label_at_offset(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  offset: usize,
) -> Option<(RedNode, String)> {
  let root = parse_file(db, project, file)
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let node = node_at_offset(root, offset.saturating_sub(1))?;
  let label_node = find_ancestor(&node, SyntaxKind::MdLinkLabel)?;
  let label = label_node.text().as_str().trim().to_lowercase();
  (!label.is_empty()).then_some((label_node, label))
}

/// Return the LSP range of a reference link label at `offset` if present.
pub fn reference_link_label_range(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  rope: &Rope,
  offset: usize,
) -> Option<Range> {
  let (label_node, _) = find_reference_link_label_at_offset(db, project, file, offset)?;
  let (start, end) = label_node.trimmed_range();
  Some(Range {
    start: byte_offset_to_lsp_position(rope, start),
    end: byte_offset_to_lsp_position(rope, end),
  })
}

/// Rename a reference link label across all matching usages and its definition in the same file.
pub fn rename_reference_link_label(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  uri: &Uri,
  rope: &Rope,
  offset: usize,
  new_name: &str,
) -> Option<WorkspaceEdit> {
  if new_name.is_empty() {
    return None;
  }
  let (_, target_label) = find_reference_link_label_at_offset(db, project, file, offset)?;
  let root = parse_file(db, project, file)
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let mut edits = Vec::new();
  collect_matching_label_edits(&root, &target_label, rope, new_name, &mut edits);
  if edits.is_empty() {
    return None;
  }
  let document_edit = TextDocumentEdit {
    text_document: OptionalVersionedTextDocumentIdentifier {
      uri: uri.clone(),
      version: None,
    },
    edits: edits.into_iter().map(OneOf::Left).collect(),
  };
  Some(WorkspaceEdit {
    changes: None,
    document_changes: Some(DocumentChanges::Edits(vec![document_edit])),
    change_annotations: None,
  })
}

fn collect_matching_label_edits(
  node: &RedNode,
  target_label: &str,
  rope: &Rope,
  new_name: &str,
  edits: &mut Vec<TextEdit>,
) {
  if node.kind() == SyntaxKind::MdLinkLabel {
    if node.text().as_str().trim().to_lowercase() == target_label {
      let (start, end) = node.trimmed_range();
      edits.push(TextEdit {
        range: Range {
          start: byte_offset_to_lsp_position(rope, start),
          end: byte_offset_to_lsp_position(rope, end),
        },
        new_text: new_name.to_string(),
      });
    }
    return;
  }
  for child in node.children() {
    collect_matching_label_edits(&child, target_label, rope, new_name, edits);
  }
}

/// If the cursor is inside an `MdHeading` node, return the heading symbol and
/// the LSP range of its inline text content (excluding `#` markers).
pub fn heading_at_offset(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  rope: &Rope,
  offset: usize,
) -> Option<(Symbol, Range)> {
  let symbol = find_heading_symbol_at_offset(db, project, file, offset)?;

  let root = parse_file(db, project, file)
    .value(db)
    .ast
    .clone()
    .node
    .clone();
  let node = node_at_offset(root, offset.saturating_sub(1))?;
  let heading_node = find_ancestor(&node, SyntaxKind::MdHeading)?;
  let heading = MdHeading::cast(heading_node)?;

  let mut inline_start: Option<usize> = None;
  let mut inline_end: Option<usize> = None;
  for inline in heading.inline_elements() {
    let start = inline.syntax().start_offset();
    let end = start + inline.syntax().text_len();
    if inline_start.is_none() || start < inline_start.unwrap() {
      inline_start = Some(start);
    }
    if inline_end.is_none() || end > inline_end.unwrap() {
      inline_end = Some(end);
    }
  }
  let (inline_start, inline_end) = (inline_start?, inline_end?);

  let range = Range {
    start: byte_offset_to_lsp_position(rope, inline_start),
    end: byte_offset_to_lsp_position(rope, inline_end),
  };
  Some((symbol, range))
}

/// If the cursor is on an `MdBlockId` node, return the block ID symbol and
/// the LSP range of the ID part (excluding the leading `^`).
pub fn block_id_at_offset(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  rope: &Rope,
  offset: usize,
) -> Option<(Symbol, Range)> {
  let symbol = find_block_id_symbol_at_offset(db, project, file, offset)?;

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
  let block_id = MdBlockId::cast(block_id_node)?;

  let (start, end) = block_id.id_range();
  let range = Range {
    start: byte_offset_to_lsp_position(rope, start),
    end: byte_offset_to_lsp_position(rope, end),
  };
  Some((symbol, range))
}

/// Collect wiki link fragment text edits for all references to a heading or block ID symbol.
/// `fragment_new_text` is the new fragment text (e.g. "New Heading" or "^new-id").
pub fn collect_wiki_fragment_edits(
  analysis: &Analysis,
  references: &[Reference],
  fragment_new_text: &str,
) -> BTreeMap<PathBuf, Vec<TextEdit>> {
  let db = analysis.db.as_ref();
  let mut edits: BTreeMap<PathBuf, Vec<TextEdit>> = BTreeMap::new();

  for reference in references {
    if reference.kind != ReferenceKind::WikiLink {
      continue;
    }
    let Some(ref_path) = reference.node.file.value(db).handle.clone().path().cloned() else {
      continue;
    };
    let Some(ref_rope) = analysis.file_rope(&ref_path) else {
      continue;
    };
    let Some(wiki_link) = MdWikiLink::cast(reference.node.node.clone()) else {
      continue;
    };
    let Some((fragment_start, fragment_end)) = wiki_link.fragment_range() else {
      continue;
    };
    edits.entry(ref_path).or_default().push(TextEdit {
      range: Range {
        start: byte_offset_to_lsp_position(&ref_rope, fragment_start),
        end: byte_offset_to_lsp_position(&ref_rope, fragment_end),
      },
      new_text: fragment_new_text.to_string(),
    });
  }

  edits
}
