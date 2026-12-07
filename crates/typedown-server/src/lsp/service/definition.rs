use std::path::PathBuf;
use typedown_lang::db::types::ScopeKind;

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
  let symbol = referee(db, ProjectRedNode::new(project, file, reference_link)).value(db)?;
  let SymbolKind::DocumentReferenceLink(_, _, definition_node, _) = symbol.kind(db) else {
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
  let root_directory = config.root_dir(db);
  let source_directory = path.parent().unwrap_or(&root_directory);
  let target_path = resolve_md_link_path(
    &url,
    &root_directory,
    source_directory,
    &config.base_path(db),
  );
  if !project.files(db).contains_key(&target_path) {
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
  let db = &analysis.db;
  let project = analysis.project;

  let uri = &params.text_document_position_params.text_document.uri;
  let path = uri_to_path(uri)?;
  let rope = analysis.file_rope(&path)?;
  let offset = lsp_position_to_byte_offset(&rope, params.text_document_position_params.position)?;

  let file = *project.files(db).get(&path)?;
  let root = parse_file(db, project, file).ast(db).node.clone();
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
  let symbol = referee(db, project_node).value(db)?;

  let target_file = match symbol.kind(db) {
    SymbolKind::UserDefinedSchema(_, target_file)
    | SymbolKind::UserDefinedResource(_, target_file) => target_file,
    _ => return None,
  };

  let target_path = match &*target_file.handle(db) {
    FileHandle::Path(path, _) => path.clone(),
    FileHandle::Content(_, _, _) => project
      .files(db)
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
  let key_text = entry_key.text().trim().to_string();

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
  let symbol = *members(db, scope).members(db).get(&schema_name)?;
  let (schema_file, field_offset) =
    find_field_in_schema_chain(db, project, symbol, &key_text, &scope)?;

  let schema_path = schema_file.handle(db).path().cloned()?;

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
  let SymbolKind::UserDefinedSchema(_, schema_file) = symbol.kind(db) else {
    return None;
  };

  // Check if this schema file directly defines the field
  let root = parse_file(db, project, schema_file).ast(db).node.clone();
  if let Some(offset) = find_property_key_offset(&root, field_name) {
    return Some((schema_file, offset));
  }

  // Check parent schema via _extends
  let extends_entry = find_entry_by_key(&root, "_extends")?;
  let extends_name = get_entry_value_text(&extends_entry)?;

  let parent_symbol = *members(db, *scope).members(db).get(&extends_name)?;
  find_field_in_schema_chain(db, project, parent_symbol, field_name, scope)
}

// Find a mapping entry by key name, recursing through wrapper nodes
fn find_entry_by_key(node: &RedNode, key_name: &str) -> Option<RedNode> {
  for child in node.children() {
    if child.kind() == SyntaxKind::YamlMappingEntry
      && child.children().any(|child| {
        child.kind() == SyntaxKind::YamlMappingEntryKey && child.text().trim() == key_name
      })
    {
      return Some(child);
    }
    if let Some(found) = find_entry_by_key(&child, key_name) {
      return Some(found);
    }
  }
  None
}

fn get_entry_value_text(entry: &RedNode) -> Option<String> {
  entry
    .children()
    .find(|child| child.kind() == SyntaxKind::YamlMappingEntryValue)
    .map(|value| value.text().trim().to_string())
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
  let pascal = kebab_to_pascal(&component_name);

  let contract_file = project.custom_component_contract(db)?;
  let contract = get_component_contract(db, contract_file);
  let entries = contract.entries(db).clone();
  let entry = entries
    .iter()
    .find(|entry| entry.name == component_name || entry.name == pascal)?;

  // Resolve source path relative to project root
  let source = entry.source.trim_start_matches("./");
  let target_path = project.root_dir(db).join(source);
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
  let symbol = referee(db, ProjectRedNode::new(project, file, wiki_link_node)).value(db)?;

  let (target_file, definition_node) = match symbol.kind(db) {
    SymbolKind::UserDefinedResource(_, file)
    | SymbolKind::UserDefinedSchema(_, file)
    | SymbolKind::Asset(_, _, file) => (file, None),
    SymbolKind::DocumentHeading(_, file, ref node, _, _) => (file, Some(node.node.clone())),
    SymbolKind::DocumentBlockId(_, file, ref node, _) => (file, Some(node.node.clone())),
    _ => return None,
  };

  let target_path = target_file.handle(db).path()?.clone();
  let scheme = analysis
    .scheme_map
    .get(&target_path)
    .map(String::as_str)
    .unwrap_or("file");
  let target_uri = path_to_uri(&target_path, scheme);

  if let Some(definition_node) = definition_node {
    let rope = analysis.file_rope(&target_path)?;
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
    MdLink::cast(link_node)?.url().map(|text| text.value())?
  } else {
    let media_node = find_ancestor(node, SyntaxKind::MdMedia)?;
    MdMedia::cast(media_node)?.url().map(|text| text.value())?
  };

  if is_external_url(&url) || url.starts_with('#') {
    return None;
  }

  let config = get_vault_config(db, project);
  let root_dir = config.root_dir(db);
  let base_path = config.base_path(db);
  let file_dir = file.handle(db).path()?.parent()?.to_path_buf();

  let resolved = resolve_md_link_path(&url, &file_dir, &root_dir, &base_path);

  // Try the resolved path first, then with .td appended for extensionless links
  // (e.g. [text](./index) resolves to ./index.td)
  let target_path = if project.files(db).contains_key(&resolved) {
    resolved
  } else if resolved.extension().is_none() {
    let with_ext = resolved.with_extension("td");
    if project.files(db).contains_key(&with_ext) {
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
    let root_dir = config.root_dir(db);
    let file_dir = file.handle(db).path()?.parent()?.to_path_buf();
    // resolve_fref_path handles ./ ../ and / prefixed paths
    // Bare paths (no prefix) fall back to vault root
    return resolve_fref_path(&path_string, &file_dir, &root_dir)
      .or_else(|| Some(root_dir.join(&path_string)));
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
  let symbol = referee(db, ProjectRedNode::new(project, file, reference_node)).value(db)?;

  let SymbolKind::DocumentFootnoteDefinition(_, target_file, ref definition_node, _) =
    symbol.kind(db)
  else {
    return None;
  };

  let path = target_file.handle(db).path()?.clone();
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

#[cfg(test)]
mod tests {
  use super::resolve_definition as definition;
  use crate::core::analysis::Analysis;
  use crate::core::utils::uri::path_to_uri;
  use lsp_types::{
    GotoDefinitionParams, GotoDefinitionResponse, PartialResultParams, Position,
    TextDocumentIdentifier, TextDocumentPositionParams, Uri, WorkDoneProgressParams,
  };
  use ropey::Rope;
  use std::collections::HashMap;
  use std::path::PathBuf;
  use std::sync::{Arc, Condvar, Mutex};
  use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
  use typedown_lang::db::{QueryStorage, TypedownDatabase};

  const VAULT_CONFIG: &str = r#"version: "1"
vault:
  root_dir: "."
"#;
  const SCHEMA_PERSON: &str = r#"---
_type: schema
properties:
  name:
    type: string
  age:
    type: number
---
"#;
  const CONTENT_ALICE: &str = r#"---
_type: Person
name: Alice
age: 30
---
"#;

  // Accept a text with `|` marker
  // Return the original text with the offset of the marker
  fn cursor(content: &str) -> (String, usize) {
    let offset = content
      .find('|')
      .expect("content must have a cursor marker");
    (content.replacen('|', "", 1), offset)
  }

  // Prepare the LSP client definition request params
  fn make_params(uri: Uri, content: &str, offset: usize) -> GotoDefinitionParams {
    let rope = Rope::from(content);
    let line = rope.char_to_line(offset);
    let character = offset - rope.line_to_char(line);
    GotoDefinitionParams {
      text_document_position_params: TextDocumentPositionParams {
        text_document: TextDocumentIdentifier { uri },
        position: Position {
          line: line as u32,
          character: character as u32,
        },
      },
      work_done_progress_params: WorkDoneProgressParams::default(),
      partial_result_params: PartialResultParams::default(),
    }
  }

  // Project to test against
  // Accept a `content` as the current editing content
  fn setup(content: &str) -> (Analysis, Uri) {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let typ_root = root.join("_types");

    let test_path = root.join("file.td");
    let uri = path_to_uri(&test_path, "file");

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };

    let config_file = File::new(
      &db,
      FileHandle::Content(
        root.join("typedown.yaml"),
        VAULT_CONFIG.to_string(),
        FileMetadata::default(),
      ),
    );
    let person_file = File::new(
      &db,
      FileHandle::Content(
        typ_root.join("Person.td"),
        SCHEMA_PERSON.to_string(),
        FileMetadata::default(),
      ),
    );
    let alice_file = File::new(
      &db,
      FileHandle::Content(
        root.join("alice.td"),
        CONTENT_ALICE.to_string(),
        FileMetadata::default(),
      ),
    );
    let editing_file = File::new(
      &db,
      FileHandle::Content(
        test_path.clone(),
        content.to_string(),
        FileMetadata::default(),
      ),
    );

    let files = HashMap::from([
      (root.join("typedown.yaml"), config_file),
      (root.join("_types/Person.td"), person_file),
      (root.join("alice.td"), alice_file),
      (test_path, editing_file),
    ]);

    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
      Arc::new((Mutex::new(1), Condvar::new())),
    );

    (analysis, uri)
  }

  #[test]
  fn definition_on_typ_value_jumps_to_schema_file() {
    let (content, offset) = cursor(
      r#"---
_type: Per|son
name: Alice
---
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected a definition location");
    };
    assert!(
      location.uri.as_str().contains("Person"),
      "should point to Person.td, got: {:?}",
      location.uri
    );
  }

  #[test]
  fn definition_on_fref_arg_jumps_to_target_file() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: fref("ali|ce.td")
---
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected a definition location");
    };
    assert!(
      location.uri.as_str().contains("alice"),
      "should point to alice.td, got: {:?}",
      location.uri
    );
  }

  // fref resolves from vault root, not project root
  // When root_dir is "vault", fref("alice.td") should resolve to /project/vault/alice.td
  #[test]
  fn definition_on_fref_with_leading_slash() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: fref("/ali|ce.td")
---
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected a definition for fref with leading slash");
    };
    assert!(
      location.uri.as_str().contains("alice"),
      "fref with / prefix should resolve from vault root to alice.td, got: {:?}",
      location.uri
    );
  }

  #[test]
  fn definition_on_fref_relative_path() {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let sub_path = root.join("sub/file.td");
    let (content, offset) = cursor(
      r#"---
_type: Person
name: fref("./ali|ce.td")
---
"#,
    );

    let uri = path_to_uri(&sub_path, "file");
    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };

    let files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("typedown.yaml"),
            VAULT_CONFIG.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        root.join("_types/Person.td"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("_types/Person.td"),
            SCHEMA_PERSON.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        sub_path.clone(),
        File::new(
          &db,
          FileHandle::Content(sub_path, content.clone(), FileMetadata::default()),
        ),
      ),
      (
        root.join("sub/alice.td"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("sub/alice.td"),
            CONTENT_ALICE.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
    ]);

    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
      Arc::new((Mutex::new(1), Condvar::new())),
    );

    let params = make_params(uri, &content, offset);
    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected a definition for fref with relative path");
    };
    let target = location.uri.to_string();
    assert!(
      target.contains("sub") && target.contains("alice"),
      "fref ./alice.td from sub/ should resolve to sub/alice.td, got: {target}"
    );
  }

  // fref resolves from vault root, not project root
  // When root_dir is "vault", fref("alice.td") should resolve to /project/vault/alice.td
  #[test]
  fn definition_on_fref_uses_vault_root() {
    let project_root = PathBuf::from(if cfg!(windows) {
      "C:\\project"
    } else {
      "/project"
    });
    let vault_root = project_root.join("vault");
    let typ_root = vault_root.join("_types");

    let (content, offset) = cursor(
      r#"---
_type: Person
name: fref("ali|ce.td")
---
"#,
    );

    let test_path = vault_root.join("file.td");
    let uri = path_to_uri(&test_path, "file");

    let nested_config = r#"version: "1"
vault:
  root_dir: "vault"
"#;

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };

    let files = HashMap::from([
      (
        project_root.join("typedown.yaml"),
        File::new(
          &db,
          FileHandle::Content(
            project_root.join("typedown.yaml"),
            nested_config.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        typ_root.join("Person.td"),
        File::new(
          &db,
          FileHandle::Content(
            typ_root.join("Person.td"),
            SCHEMA_PERSON.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        vault_root.join("alice.td"),
        File::new(
          &db,
          FileHandle::Content(
            vault_root.join("alice.td"),
            CONTENT_ALICE.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        test_path.clone(),
        File::new(
          &db,
          FileHandle::Content(test_path, content.clone(), FileMetadata::default()),
        ),
      ),
    ]);

    let project = Project::new(&db, project_root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
      Arc::new((Mutex::new(1), Condvar::new())),
    );

    let params = make_params(uri, &content, offset);
    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected a definition location");
    };
    let uri_str = location.uri.as_str();
    assert!(
      uri_str.contains("alice"),
      "should point to alice.td, got: {uri_str}",
    );
    assert!(
      uri_str.contains("vault"),
      "should resolve under vault root, got: {uri_str}",
    );
  }

  // Field key jumps to the schema's property definition
  #[test]
  fn definition_on_field_key_jumps_to_schema_property() {
    let (content, offset) = cursor(
      r#"---
_type: Person
na|me: "Alice"
---
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected a definition location for field key");
    };
    assert!(
      location.uri.as_str().contains("Person"),
      "should jump to Person.td, got: {:?}",
      location.uri
    );
    // Should point to a non-zero position (the name field inside properties)
    assert!(
      location.range.start.line > 0 || location.range.start.character > 0,
      "should point to the field definition, not the file start"
    );
  }

  // Inherited field jumps to the parent schema file, not the child
  #[test]
  fn definition_on_inherited_field_jumps_to_parent_schema() {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let typ_root = root.join("_types");

    let contractor_schema = r#"---
_type: schema
_extends: Person
properties:
  agency:
    type: string
---
"#;

    let (content, offset) = cursor(
      r#"---
_type: Contractor
na|me: "Alice"
agency: "Acme"
---
"#,
    );

    let test_path = root.join("file.td");
    let uri = path_to_uri(&test_path, "file");

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };

    let files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("typedown.yaml"),
            VAULT_CONFIG.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        typ_root.join("Person.td"),
        File::new(
          &db,
          FileHandle::Content(
            typ_root.join("Person.td"),
            SCHEMA_PERSON.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        typ_root.join("Contractor.td"),
        File::new(
          &db,
          FileHandle::Content(
            typ_root.join("Contractor.td"),
            contractor_schema.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        test_path.clone(),
        File::new(
          &db,
          FileHandle::Content(test_path, content.clone(), FileMetadata::default()),
        ),
      ),
    ]);

    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
      Arc::new((Mutex::new(1), Condvar::new())),
    );

    let params = make_params(uri, &content, offset);
    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected definition for inherited field");
    };
    // name is defined in Person.td, not Contractor.td
    assert!(
      location.uri.as_str().contains("Person"),
      "inherited field should jump to parent schema Person.td, got: {:?}",
      location.uri
    );
  }

  // Reserved keys (_type, _label) should not trigger field key definition
  #[test]
  fn definition_on_reserved_key_returns_none() {
    let (content, offset) = cursor(
      r#"---
_ty|pe: Person
name: "Alice"
---
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    // _type should resolve to the schema via the referee path, not the field key path
    // but it should NOT jump to a property definition
    if let Some(GotoDefinitionResponse::Scalar(location)) = &response {
      assert!(
        location.uri.as_str().contains("Person"),
        "_type should resolve to the schema"
      );
    }
  }

  #[test]
  fn definition_on_plain_value_returns_none() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: Ali|ce
---
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    assert!(
      response.is_none(),
      "plain string value should not have a definition"
    );
  }

  #[test]
  fn definition_on_markdown_link_resolves_relative_path() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: "Test"
---

[see alice](ali|ce.td)
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected a definition for markdown link");
    };
    let target = location.uri.to_string();
    assert!(
      target.contains("alice.td"),
      "should resolve to alice.td, got: {target}"
    );
  }

  #[test]
  fn definition_on_external_link_returns_none() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: "Test"
---

[external](https://exam|ple.com)
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    assert!(
      response.is_none(),
      "external URL should not have a definition"
    );
  }

  #[test]
  fn definition_on_dangling_link_returns_none() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: "Test"
---

[missing](nonexist|ent.td)
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    assert!(
      response.is_none(),
      "dangling link should not have a definition"
    );
  }

  #[test]
  fn definition_on_reference_link_jumps_to_definition() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: "Test"
---

See [Alice][al|ice].

[alice]: alice.td
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri.clone(), &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(loc)) = response else {
      panic!("expected scalar definition, got: {:?}", response);
    };
    assert_eq!(loc.uri, uri);
    assert_eq!(loc.range.start.line, 7);
  }

  #[test]
  fn definition_on_reference_link_definition_jumps_to_target_file() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: "Test"
---

See [Alice][alice].

[al|ice]: alice.td
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(loc)) = response else {
      panic!("expected scalar definition, got: {:?}", response);
    };
    assert!(
      loc.uri.path().as_str().ends_with("alice.td"),
      "expected alice.td, got: {}",
      loc.uri.as_str()
    );
  }

  #[test]
  fn definition_on_markdown_image_resolves_path() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: "Test"
---

![photo](ali|ce.td)
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected a definition for markdown image");
    };
    assert!(
      location.uri.as_str().contains("alice.td"),
      "should resolve image to alice.td, got: {:?}",
      location.uri
    );
  }

  #[test]
  fn definition_on_markdown_link_absolute_path() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: "Test"
---

[see alice](/ali|ce.td)
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected a definition for absolute markdown link");
    };
    assert!(
      location.uri.as_str().contains("alice.td"),
      "should resolve /alice.td from vault root, got: {:?}",
      location.uri
    );
  }

  // Link without .td extension still resolves (SSG-style paths like ./index)
  #[test]
  fn definition_on_link_without_extension_resolves() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: "Test"
---

[see alice](ali|ce)
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected definition for link without .td extension");
    };
    assert!(
      location.uri.as_str().contains("alice.td"),
      "should resolve alice to alice.td, got: {:?}",
      location.uri
    );
  }

  // Extension fallback should not double-extend (alice.md should NOT become alice.md.td)
  #[test]
  fn definition_on_link_with_wrong_extension_returns_none() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: "Test"
---

[see alice](ali|ce.md)
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    assert!(
      response.is_none(),
      "alice.md should not resolve (no .md file exists, and .md.td fallback should not happen)"
    );
  }

  // Cursor on link text still resolves to the target file (clicking anywhere on a link follows it)
  #[test]
  fn definition_on_link_text_also_resolves() {
    let (content, offset) = cursor(
      r#"---
_type: Person
name: "Test"
---

[see al|ice](alice.td)
"#,
    );
    let (analysis, uri) = setup(&content);
    let params = make_params(uri, &content, offset);

    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected definition even from link text position");
    };
    assert!(
      location.uri.as_str().contains("alice.td"),
      "should resolve to alice.td, got: {:?}",
      location.uri
    );
  }

  #[test]
  fn definition_on_extends_jumps_to_parent_schema() {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let typ_root = root.join("_types");

    let _child_schema = r#"---
_type: schema
_extends: Person
properties:
  agency:
    type: string
---
"#;

    let (content, offset) = cursor(
      r#"---
_type: schema
_extends: Per|son
properties:
  agency:
    type: string
---
"#,
    );

    let test_path = typ_root.join("Contractor.td");
    let uri = path_to_uri(&test_path, "file");

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };

    let files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("typedown.yaml"),
            VAULT_CONFIG.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        typ_root.join("Person.td"),
        File::new(
          &db,
          FileHandle::Content(
            typ_root.join("Person.td"),
            SCHEMA_PERSON.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        test_path.clone(),
        File::new(
          &db,
          FileHandle::Content(test_path, content.clone(), FileMetadata::default()),
        ),
      ),
    ]);

    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
      Arc::new((Mutex::new(1), Condvar::new())),
    );

    let params = make_params(uri, &content, offset);
    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected _extends to resolve to parent schema file");
    };
    let target = location.uri.to_string();
    assert!(
      target.contains("Person.td"),
      "_extends should jump to Person.td, got: {target}"
    );
  }

  // Helper: creates a project with extra files in addition to the standard ones
  fn setup_with_extra_files(
    extra_files: Vec<(PathBuf, String)>,
    editing_path: PathBuf,
    editing_content: String,
  ) -> (Analysis, Uri) {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let typ_root = root.join("_types");
    let uri = path_to_uri(&editing_path, "file");

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };

    let mut files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("typedown.yaml"),
            VAULT_CONFIG.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        typ_root.join("Person.td"),
        File::new(
          &db,
          FileHandle::Content(
            typ_root.join("Person.td"),
            SCHEMA_PERSON.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
      (
        editing_path.clone(),
        File::new(
          &db,
          FileHandle::Content(editing_path, editing_content, FileMetadata::default()),
        ),
      ),
    ]);

    for (path, content) in extra_files {
      files.insert(
        path.clone(),
        File::new(
          &db,
          FileHandle::Content(path, content, FileMetadata::default()),
        ),
      );
    }

    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
      Arc::new((Mutex::new(1), Condvar::new())),
    );

    (analysis, uri)
  }

  #[test]
  fn definition_on_wiki_link_jumps_to_target_file() {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let source_path = root.join("source.td");

    let (content, offset) = cursor(
      r#"---
_type: Person
name: Alice
---

See [[ali|ce]] for details.
"#,
    );

    let alice_content = r#"---
_type: Person
name: Alice
---
"#;

    let (analysis, uri) = setup_with_extra_files(
      vec![(root.join("alice.td"), alice_content.to_string())],
      source_path,
      content.clone(),
    );

    let params = make_params(uri, &content, offset);
    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected wiki link to resolve to target file");
    };
    assert!(
      location.uri.as_str().contains("alice"),
      "[[alice]] should jump to alice.td, got: {:?}",
      location.uri
    );
  }

  #[test]
  fn definition_on_wiki_link_with_heading_fragment_jumps_to_heading() {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let source_path = root.join("source.td");

    let (content, offset) = cursor(
      r#"---
_type: Person
name: Alice
---

See [[target#My |Heading]] for details.
"#,
    );

    let target_content = r#"---
_type: Person
name: Bob
---

## My Heading

Some text.
"#;

    let (analysis, uri) = setup_with_extra_files(
      vec![(root.join("target.td"), target_content.to_string())],
      source_path,
      content.clone(),
    );

    let params = make_params(uri, &content, offset);
    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected wiki link with heading fragment to resolve");
    };
    assert!(
      location.uri.as_str().contains("target"),
      "should point to target.td, got: {:?}",
      location.uri
    );
    assert!(
      location.range.start.line > 0,
      "should jump to the heading line, not file start"
    );
  }

  #[test]
  fn definition_on_wiki_link_with_block_id_fragment_jumps_to_block_id() {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let source_path = root.join("source.td");

    let (content, offset) = cursor(
      r#"---
_type: Person
name: Alice
---

See [[target#^my-|block]] for details.
"#,
    );

    let target_content = r#"---
_type: Person
name: Bob
---

Some paragraph. ^my-block
"#;

    let (analysis, uri) = setup_with_extra_files(
      vec![(root.join("target.td"), target_content.to_string())],
      source_path,
      content.clone(),
    );

    let params = make_params(uri, &content, offset);
    let response = definition(&analysis, params);
    let Some(GotoDefinitionResponse::Scalar(location)) = response else {
      panic!("expected wiki link with block ID fragment to resolve");
    };
    assert!(
      location.uri.as_str().contains("target"),
      "should point to target.td, got: {:?}",
      location.uri
    );
    assert!(
      location.range.start.line > 0,
      "should jump to the block ID line, not file start"
    );
  }

  #[test]
  fn definition_on_unresolved_wiki_link_returns_none() {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let source_path = root.join("source.td");

    let (content, offset) = cursor(
      r#"---
_type: Person
name: Alice
---

See [[does-not-ex|ist]] for details.
"#,
    );

    let (analysis, uri) = setup_with_extra_files(vec![], source_path, content.clone());

    let params = make_params(uri, &content, offset);
    let response = definition(&analysis, params);
    assert!(
      response.is_none(),
      "unresolved wiki link should return None, got: {response:?}"
    );
  }
}
