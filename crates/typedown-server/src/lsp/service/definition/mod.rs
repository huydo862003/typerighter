#[cfg(test)]
mod tests;

use std::path::PathBuf;
use typedown_lang::db::types::ScopeKind;
use typedown_lang::syntax::ast::{IdentLit, YamlMappingEntry};
use typedown_types::istr::IStr;

use lsp_types::{GotoDefinitionParams, GotoDefinitionResponse, Location, Range, Uri};
use ropey::Rope;
use std::path::Path;

use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::get_component_contract::get_component_contract;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::members::members;
use typedown_lang::db::derived::name_resolver::referee::referee;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::types::{
  File, FileHandle, Project, ProjectRedNode, Scope, Symbol, SymbolKind,
};
use typedown_lang::db::utils::kebab_to_pascal;
use typedown_lang::db::utils::{get_mapping_schema_name, is_external_url, resolve_fref_path};
use typedown_lang::syntax::ast::StringLit;
use typedown_lang::syntax::ast::{
  AstNode, MdContainerBlock, MdContainerShorthand, MdLink, MdLinkReferenceDefinition, MdMedia,
};
use typedown_lang::syntax::red::RedNode;
use typedown_lang::syntax::syntax_kind::SyntaxKind;

use crate::core::analysis::Analysis;
use crate::core::utils::ast::{
  containing_fref_expr, find_ancestor, get_nearest_expr_ancestor, node_at_offset,
};
use crate::core::utils::position::{byte_offset_to_lsp_position, lsp_position_to_byte_offset};
use crate::core::utils::uri::{path_to_uri, uri_to_path};
use typedown_lang::db::utils::resolve_md_link_path;

fn resolve_reference_link_definition(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  uri: &Uri,
  rope: &Rope,
  node: &RedNode,
) -> Option<GotoDefinitionResponse> {
  let reference_link = find_ancestor(node, SyntaxKind::MdReferenceLink)?;
  let symbol = referee(db, ProjectRedNode::new(project, file, reference_link))
    .value(db)
    .value?;
  let SymbolKind::DocumentReferenceLink(_, _, ref definition_node, _) = symbol.value(db).kind
  else {
    return None;
  };
  let (start, end) = definition_node.node.trimmed_range();
  Some(GotoDefinitionResponse::Scalar(Location {
    uri: uri.clone(),
    range: Range {
      start: byte_offset_to_lsp_position(rope, start),
      end: byte_offset_to_lsp_position(rope, end),
    },
  }))
}

fn resolve_reference_link_target(
  db: &TypedownDatabase,
  project: Project,
  path: &Path,
  uri: &Uri,
  node: &RedNode,
) -> Option<GotoDefinitionResponse> {
  let reference_definition_node = find_ancestor(node, SyntaxKind::MdLinkReferenceDefinition)?;
  let reference_definition = MdLinkReferenceDefinition::cast(reference_definition_node)?;
  let (url, _) = reference_definition.url_and_title()?;
  if is_external_url(&url) {
    return None;
  }
  let config = get_vault_config(db, project);
  let root_directory = &config.value(db).root_dir;
  let source_directory = path.parent().unwrap_or(root_directory);
  let target_path = resolve_md_link_path(
    &url,
    root_directory,
    source_directory,
    &config.value(db).base_path,
  );
  if !project.value(db).files.contains_key(&target_path) {
    return None;
  }
  let scheme = uri.scheme().map(|scheme| scheme.as_str()).unwrap_or("file");
  Some(GotoDefinitionResponse::Scalar(Location {
    uri: path_to_uri(&target_path, scheme),
    range: Range::default(),
  }))
}

pub fn resolve_definition(
  analysis: &Analysis,
  params: GotoDefinitionParams,
) -> Option<GotoDefinitionResponse> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let uri = &params.text_document_position_params.text_document.uri;
  let path = uri_to_path(uri)?;
  let rope = analysis.file_rope(&path)?;
  let offset = lsp_position_to_byte_offset(&rope, params.text_document_position_params.position)?;

  let file = *project.value(db).files.clone().get(&path)?;
  let root = parse_file(db, project, file).value(db).ast.node.clone();
  let lookup = offset.saturating_sub(1);
  let node = node_at_offset(root, lookup)?;

  if let Some(response) = resolve_reference_link_definition(db, project, file, uri, &rope, &node) {
    return Some(response);
  }
  if let Some(response) = resolve_reference_link_target(db, project, &path, uri, &node) {
    return Some(response);
  }

  // Field key: jump to the property definition in the schema file
  if let Some(response) = resolve_field_key_definition(analysis, db, project, &node) {
    return Some(response);
  }

  // fref("path") string argument: jump to the referenced file
  if let Some(target_path) = get_fref_target(db, project, file, &node) {
    let scheme = analysis
      .scheme_map
      .get(&target_path)
      .map(String::as_str)
      .unwrap_or("file");
    let target_uri = path_to_uri(&target_path, scheme);
    let location = Location {
      uri: target_uri,
      range: Range::default(),
    };
    return Some(GotoDefinitionResponse::Scalar(location));
  }

  // Container component name: jump to the component source file
  if let Some(response) = resolve_component_definition(analysis, db, project, &node) {
    return Some(response);
  }

  // Footnote ref: [^label] -> jump to [^label]: definition
  if let Some(response) = resolve_footnote_definition(analysis, db, project, file, &node) {
    return Some(response);
  }

  // Wiki link: [[Note]], [[Note#Heading]], [[Note#^blockid]], [[#Heading]]
  if let Some(response) = resolve_wiki_link_definition(analysis, db, project, file, &node) {
    return Some(response);
  }

  // Markdown link or image: resolve the URL to a file path
  if let Some(response) = resolve_markdown_link_definition(analysis, db, project, file, &node) {
    return Some(response);
  }

  // Identifier or type reference: resolve via referee
  let expr = get_nearest_expr_ancestor(&node)?;
  let project_node = ProjectRedNode::new(project, file, expr.syntax().clone());
  let symbol = referee(db, project_node).value(db).value?;

  let target_file = match symbol.value(db).kind {
    SymbolKind::UserDefinedSchema(_, target_file)
    | SymbolKind::UserDefinedResource(_, target_file) => target_file,
    _ => return None,
  };

  let target_path = match target_file.value(db).handle.clone() {
    FileHandle::Path(path, _) => path.clone(),
    FileHandle::Content(_, _, _) => project
      .value(db)
      .files
      .iter()
      .find(|(_, file)| **file == target_file)
      .map(|(project, _)| project.clone())?,
  };

  let scheme = analysis
    .scheme_map
    .get(&target_path)
    .map(String::as_str)
    .unwrap_or("file");
  let target_uri = path_to_uri(&target_path, scheme);
  let location = Location {
    uri: target_uri,
    range: Range::default(),
  };
  Some(GotoDefinitionResponse::Scalar(location))
}

// Jump from a field key to its property definition in the schema file
fn resolve_field_key_definition(
  analysis: &Analysis,
  db: &TypedownDatabase,
  project: Project,
  node: &RedNode,
) -> Option<GotoDefinitionResponse> {
  // Must be on a mapping entry key
  let entry_key = find_ancestor(node, SyntaxKind::YamlMappingEntryKey)?;
  let key_text = entry_key
    .parent()
    .and_then(YamlMappingEntry::cast)
    .and_then(|typed| typed.key())?
    .as_str()
    .to_string();

  // Skip reserved keys
  if key_text.starts_with('_') {
    return None;
  }

  // Find the enclosing mapping and its _type
  let entry = entry_key.parent()?;
  let mapping = find_ancestor(&entry, SyntaxKind::YamlMapping)?;
  let schema_name = get_mapping_schema_name(&mapping)?;

  // Resolve the schema and walk the _extends chain to find the file that defines the field
  let scope = Scope::new(db, ScopeKind::Project(project));
  let symbol = *members(db, scope).value(db).members.get(&schema_name)?;
  let (schema_file, field_offset) =
    find_field_in_schema_chain(db, project, symbol, &key_text, &scope)?;

  let schema_path = schema_file.value(db).handle.path().cloned()?;

  let scheme = analysis
    .scheme_map
    .get(&schema_path)
    .map(String::as_str)
    .unwrap_or("file");
  let target_uri = path_to_uri(&schema_path, scheme);

  let schema_rope = analysis.file_rope(&schema_path)?;
  let position = byte_offset_to_lsp_position(&schema_rope, field_offset);

  Some(GotoDefinitionResponse::Scalar(Location {
    uri: target_uri,
    range: Range {
      start: position,
      end: position,
    },
  }))
}

// Walk the schema's _extends chain to find which file defines the given field
fn find_field_in_schema_chain(
  db: &TypedownDatabase,
  project: Project,
  symbol: Symbol,
  field_name: &str,
  scope: &Scope,
) -> Option<(File, usize)> {
  let SymbolKind::UserDefinedSchema(_, schema_file) = symbol.value(db).kind else {
    return None;
  };

  // Check if this schema file directly defines the field
  let root = parse_file(db, project, schema_file)
    .value(db)
    .ast
    .node
    .clone();
  if let Some(offset) = find_property_key_offset(&root, field_name) {
    return Some((schema_file, offset));
  }

  // Check parent schema via _extends
  let extends_entry = find_entry_by_key(&root, "_extends")?;
  let extends_name = get_entry_value_text(&extends_entry)?;

  let parent_symbol = *members(db, *scope).value(db).members.get(&extends_name)?;
  find_field_in_schema_chain(db, project, parent_symbol, field_name, scope)
}

// Find a mapping entry by key name, recursing through wrapper nodes
fn find_entry_by_key(node: &RedNode, key_name: &str) -> Option<RedNode> {
  for child in node.children() {
    if child.kind() == SyntaxKind::YamlMappingEntry
      && YamlMappingEntry::cast(child.clone())
        .and_then(|typed| typed.key())
        .is_some_and(|key| key.as_str() == key_name)
    {
      return Some(child);
    }
    if let Some(found) = find_entry_by_key(&child, key_name) {
      return Some(found);
    }
  }
  None
}

fn get_entry_value_text(entry: &RedNode) -> Option<IStr> {
  let value = entry
    .children()
    .find(|child| child.kind() == SyntaxKind::YamlMappingEntryValue)?;
  value.children().find_map(IdentLit::cast)?.value()
}

fn get_entry_key_offset(entry: &RedNode) -> Option<usize> {
  entry
    .children()
    .find(|child| child.kind() == SyntaxKind::YamlMappingEntryKey)
    .map(|key| key.start_offset())
}

// Find the offset of a property key inside a schema's properties block
fn find_property_key_offset(root: &RedNode, field_name: &str) -> Option<usize> {
  let props_entry = find_entry_by_key(root, "properties")?;
  let props_value = props_entry
    .children()
    .find(|child| child.kind() == SyntaxKind::YamlMappingEntryValue)?;
  let field_entry = find_entry_by_key(&props_value, field_name)?;
  get_entry_key_offset(&field_entry)
}

// Go to definition for container component names
fn resolve_component_definition(
  analysis: &Analysis,
  db: &TypedownDatabase,
  project: Project,
  node: &RedNode,
) -> Option<GotoDefinitionResponse> {
  // Must be an Ident that is a direct child of a container block
  if node.kind() != SyntaxKind::Ident {
    return None;
  }
  let parent = node.parent()?;
  let component_name = MdContainerBlock::cast(parent.clone())
    .and_then(|block| block.label())
    .or_else(|| MdContainerShorthand::cast(parent).and_then(|container| container.label()))?;
  let component_name_str = component_name.to_string();
  let pascal = kebab_to_pascal(&component_name_str);

  let contract_file = project.value(db).custom_component_contract?;
  let contract = get_component_contract(db, contract_file);
  let entries = &contract.value(db).entries;
  let entry = entries
    .iter()
    .find(|entry| entry.name == component_name_str || entry.name == pascal)?;

  // Resolve source path relative to project root
  let source = entry.source.trim_start_matches("./");
  let target_path = project.value(db).root_dir.join(source);
  if !target_path.exists() {
    return None;
  }

  let scheme = analysis
    .scheme_map
    .get(&target_path)
    .map(String::as_str)
    .unwrap_or("file");
  let target_uri = path_to_uri(&target_path, scheme);

  Some(GotoDefinitionResponse::Scalar(Location {
    uri: target_uri,
    range: Range::default(),
  }))
}

// Go to definition for wiki links: [[Note]], [[Note#Heading]], [[Note#^blockid]], [[#Heading]]
fn resolve_wiki_link_definition(
  analysis: &Analysis,
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
) -> Option<GotoDefinitionResponse> {
  let wiki_link_node = find_ancestor(node, SyntaxKind::MdWikiLink)?;
  let symbol = referee(db, ProjectRedNode::new(project, file, wiki_link_node))
    .value(db)
    .value?;

  let (target_file, definition_node) = match symbol.value(db).kind {
    SymbolKind::UserDefinedResource(_, file)
    | SymbolKind::UserDefinedSchema(_, file)
    | SymbolKind::Asset(_, _, file) => (file, None),
    SymbolKind::DocumentHeading(_, file, ref node, _, _) => (file, Some(node.node.clone())),
    SymbolKind::DocumentBlockId(_, file, ref node, _) => (file, Some(node.node.clone())),
    _ => return None,
  };

  let target_path = target_file.value(db).handle.path()?;
  let scheme = analysis
    .scheme_map
    .get(target_path)
    .map(String::as_str)
    .unwrap_or("file");
  let target_uri = path_to_uri(target_path, scheme);

  if let Some(definition_node) = definition_node {
    let rope = analysis.file_rope(target_path)?;
    let (start_offset, end_offset) = definition_node.trimmed_range();
    let start = byte_offset_to_lsp_position(&rope, start_offset);
    let end = byte_offset_to_lsp_position(&rope, end_offset);
    return Some(GotoDefinitionResponse::Scalar(Location {
      uri: target_uri,
      range: Range { start, end },
    }));
  }

  Some(GotoDefinitionResponse::Scalar(Location {
    uri: target_uri,
    range: Range::default(),
  }))
}

// Go to definition for URLs in markdown links and images
fn resolve_markdown_link_definition(
  analysis: &Analysis,
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
) -> Option<GotoDefinitionResponse> {
  // Find the enclosing MdLink or MdMedia
  let url = if let Some(link_node) = find_ancestor(node, SyntaxKind::MdLink) {
    MdLink::cast(link_node)?
      .url()
      .map(|text| text.value().to_string())?
  } else {
    let media_node = find_ancestor(node, SyntaxKind::MdMedia)?;
    MdMedia::cast(media_node)?
      .url()
      .map(|text| text.value().to_string())?
  };

  if is_external_url(&url) || url.starts_with('#') {
    return None;
  }

  let config = get_vault_config(db, project);
  let root_dir = config.value(db).root_dir.clone();
  let base_path = config.value(db).base_path.clone();
  let file_dir = file.value(db).handle.path()?.parent()?.to_path_buf();

  let resolved = resolve_md_link_path(&url, &file_dir, &root_dir, &base_path);

  // Try the resolved path first, then with .td appended for extensionless links
  // (e.g. [text](./index) resolves to ./index.td)
  let target_path = if project.value(db).files.contains_key(&resolved) {
    resolved
  } else if resolved.extension().is_none() {
    let with_ext = resolved.with_extension("td");
    if project.value(db).files.clone().contains_key(&with_ext) {
      with_ext
    } else {
      return None;
    }
  } else {
    return None;
  };

  let scheme = analysis
    .scheme_map
    .get(&target_path)
    .map(String::as_str)
    .unwrap_or("file");
  let target_uri = path_to_uri(&target_path, scheme);
  Some(GotoDefinitionResponse::Scalar(Location {
    uri: target_uri,
    range: Range::default(),
  }))
}

// Resolve the target path from a fref() string argument
fn get_fref_target(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
) -> Option<PathBuf> {
  let call_expr = containing_fref_expr(node)?;

  if let Some(first_arg) = call_expr.args().into_iter().next()
    && let Some(path_string) =
      StringLit::cast(first_arg.syntax().clone()).and_then(|string| string.plain_value())
  {
    let config = get_vault_config(db, project);
    let root_dir = &config.value(db).root_dir;
    let file_dir = file.value(db).handle.path()?.parent()?.to_path_buf();
    // Resolve_fref_path handles ./ ../ and / prefixed paths
    // Bare paths (no prefix) fall back to vault root
    return resolve_fref_path(path_string.as_str(), &file_dir, root_dir)
      .or_else(|| Some(root_dir.join(path_string.as_str())));
  }
  None
}

fn resolve_footnote_definition(
  analysis: &Analysis,
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
) -> Option<GotoDefinitionResponse> {
  let reference_node = find_ancestor(node, SyntaxKind::MdFootnoteRef)?;
  let symbol = referee(db, ProjectRedNode::new(project, file, reference_node))
    .value(db)
    .value?;

  let SymbolKind::DocumentFootnoteDefinition(_, target_file, ref definition_node, _) =
    symbol.value(db).kind
  else {
    return None;
  };

  let path = target_file.value(db).handle.path()?.clone();
  let scheme = analysis
    .scheme_map
    .get(&path)
    .map(String::as_str)
    .unwrap_or("file");
  let target_uri = path_to_uri(&path, scheme);
  let rope = analysis.file_rope(&path)?;
  let (start_offset, end_offset) = definition_node.node.trimmed_range();
  let start = byte_offset_to_lsp_position(&rope, start_offset);
  let end = byte_offset_to_lsp_position(&rope, end_offset);
  Some(GotoDefinitionResponse::Scalar(Location {
    uri: target_uri,
    range: Range { start, end },
  }))
}
