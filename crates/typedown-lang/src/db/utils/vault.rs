use crate::db::TypedownDatabase;
use crate::db::derived::parse_file::parse_file;
use crate::db::derived::vault_file_index::vault_file_index;
use crate::db::types::{File, Project};
use crate::db::utils::path::strip_content_extension;
use crate::syntax::ast::{AstNode, DictEntry, IdentLit, SourceFile, YamlMappingEntry};
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;
use typedown_types::istr::IStr;

/// Find a vault file matching `resource_name` using Obsidian-style resolution
///
/// Resolution order:
/// 1. If `resource_name` contains `/`, try exact vault-relative path match (no extension, `.td`, `.md`)
/// 2. Exact case-sensitive stem match: shallowest path wins when multiple match
/// 3. Case-insensitive stem match: shallowest path wins
pub fn find_file_by_resource_name(
  db: &TypedownDatabase,
  project: Project,
  resource_name: &str,
) -> Option<File> {
  let index = vault_file_index(db, project);
  let stems = index.value(db).stems.clone();
  let lowercase_stems = index.value(db).lowercase_stems.clone();
  let vault_paths = index.value(db).vault_paths.clone();

  if resource_name.contains('/') {
    let key = IStr::new(strip_content_extension(resource_name));
    if let Some(file) = vault_paths.get(&key) {
      return Some(*file);
    }
  }

  stems
    .get(&IStr::new(resource_name))
    .or_else(|| lowercase_stems.get(&IStr::new(&resource_name.to_lowercase())))
    .copied()
}

// Whether a container name is a built-in callout type
pub fn is_callout(name: &str) -> bool {
  matches!(
    name,
    "tip" | "info" | "warning" | "danger" | "details" | "note" | "important" | "caution"
  )
}

/// Check if a file has no frontmatter (schemaless)
pub fn is_schemaless_file(db: &TypedownDatabase, project: Project, file: File) -> bool {
  let result = parse_file(db, project, file);
  let root = result.value(db).ast.node.clone();
  let source_file = match SourceFile::cast(root) {
    Some(source_file) => source_file,
    None => return false,
  };
  !source_file.has_nonempty_frontmatter()
}

/// Find the value of the _type field in a mapping or dict node
pub fn get_mapping_schema_name(mapping: &RedNode) -> Option<IStr> {
  for entry in mapping.children() {
    // Block mapping entry
    if entry.kind() == SyntaxKind::YamlMappingEntry {
      let typed = YamlMappingEntry::cast(entry.clone())?;
      if typed.key() != Some(IStr::constant_builtin_type()) {
        continue;
      }
      let value = entry
        .children()
        .find(|child| child.kind() == SyntaxKind::YamlMappingEntryValue)?;
      let ident = value.children().find_map(IdentLit::cast)?;
      return ident.value();
    }
    // Flow dict entry
    if entry.kind() == SyntaxKind::DictEntry {
      let typed = DictEntry::cast(entry.clone())?;
      if typed.key() != Some(IStr::constant_builtin_type()) {
        continue;
      }
      let value = entry
        .children()
        .find(|child| child.kind() == SyntaxKind::DictEntryValue)?;
      let ident = value.children().find_map(IdentLit::cast)?;
      return ident.value();
    }
  }
  None
}
