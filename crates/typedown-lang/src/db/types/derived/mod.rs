//! Derived types for the incremental database

use typedown_types::istr::IStr;
pub mod obj_system;
pub mod symbol;

pub use obj_system::*;
pub use symbol::*;

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::db::types::FuncSignature;
use crate::syntax::diagnostic::{TdDiagnostic, TdDiagnosticKind};

use crate::db::TypedownDatabase;
use crate::syntax::ast::{
  AstNode, DictLit, ListLit, SourceFile, YamlFrontmatter, YamlMapping, YamlSequence,
};
use crate::syntax::red::RedNode;
use typedown_incremental::query_derived;

use super::inputs::{File, FileHandle, Project};

use crate::syntax::syntax_kind::SyntaxKind;

pub type ProjectRedNodeKey = (
  /* file */ File,
  /* kind */ SyntaxKind,
  /* end_offset */ usize,
  /* text_len */ usize,
);

/// A RedNode bound to a file
/// Carries the file identity so  can use O(1) hashing
/// (file mtime + offset + kind + text_len) instead of recursively walking the tree
#[derive(Clone, Debug)]
pub struct ProjectRedNode {
  pub project: Project,
  pub file: File,
  pub node: RedNode,
}

impl PartialEq for ProjectRedNode {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.project == other.project && self.key() == other.key()
  }
}

impl Eq for ProjectRedNode {}

impl std::hash::Hash for ProjectRedNode {
  #[inline]
  fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
    self.project.hash(state);
    self.key().hash(state);
  }
}

impl ProjectRedNode {
  pub fn new(project: Project, file: File, node: RedNode) -> Self {
    Self {
      project,
      file,
      node,
    }
  }

  /// Cheap O(1) identity key: `(file, kind, end_offset, text_len)`
  #[inline]
  pub fn key(&self) -> ProjectRedNodeKey {
    (
      self.file,
      self.node.kind(),
      self.node.end_offset(),
      self.node.text_len(),
    )
  }

  pub fn mapping_entries(&self) -> Option<Vec<(IStr, ProjectRedNode)>> {
    let project = self.project;
    let file = self.file;
    let node = self.node.clone();

    if let Some(source_file) = SourceFile::cast(node.clone()) {
      let frontmatter_node = source_file
        .frontmatter()
        .map(|frontmatter| ProjectRedNode::new(project, file, frontmatter.syntax().clone()))?;
      return frontmatter_node.mapping_entries();
    }
    if let Some(frontmatter) = YamlFrontmatter::cast(node.clone()) {
      let mapping = frontmatter.mapping()?;
      return Some(
        mapping
          .entries()
          .map(|(key, value)| {
            (
              key,
              ProjectRedNode::new(project, file, value.syntax().clone()),
            )
          })
          .collect(),
      );
    }
    if let Some(mapping) = YamlMapping::cast(node.clone()) {
      return Some(
        mapping
          .entries()
          .map(|(key, value)| {
            (
              key,
              ProjectRedNode::new(project, file, value.syntax().clone()),
            )
          })
          .collect(),
      );
    }
    if let Some(dict) = DictLit::cast(node) {
      return Some(
        dict
          .entries()
          .filter_map(|entry| {
            let key = entry.key()?;
            let value = entry.value()?;
            Some((
              key,
              ProjectRedNode::new(project, file, value.syntax().clone()),
            ))
          })
          .collect(),
      );
    }
    None
  }

  pub fn sequence_items(&self) -> Option<Vec<ProjectRedNode>> {
    let project = self.project;
    let file = self.file;
    let node = self.node.clone();

    if let Some(sequence) = YamlSequence::cast(node.clone()) {
      return Some(
        sequence
          .values()
          .map(|value| ProjectRedNode::new(project, file, value.syntax().clone()))
          .collect(),
      );
    }
    if let Some(list) = ListLit::cast(node) {
      return Some(
        list
          .items()
          .filter_map(|item| item.value())
          .map(|value| ProjectRedNode::new(project, file, value.syntax().clone()))
          .collect(),
      );
    }
    None
  }
}

impl std::ops::Deref for ProjectRedNode {
  type Target = RedNode;

  fn deref(&self) -> &RedNode {
    &self.node
  }
}

#[derive(Clone, Debug, PartialEq, Eq, Default, Hash)]
pub struct CustomLayoutConfig {
  // Custom layout component path (theme.layout as string)
  pub component: Option<String>,
  // Slot name -> registered component name
  pub slots: BTreeMap<String, String>,
  // Custom not-found page component path
  pub not_found: Option<String>,
}

#[allow(clippy::too_many_arguments)]
#[query_derived(TypedownDatabase)]
pub struct VaultConfigResult<'db> {
  version: String,
  root_dir: PathBuf,
  base_path: String,
  origin: Option<String>,
  lang: String,
  site_title: String,
  site_description: String,
  repo_url: Option<String>,
  repo_root: Option<String>,
  author: Option<String>,
  license: Option<String>,
  public_dir: String,
  // (text, link, icon_name) tuples for // compatibility
  nav_items: Vec<(String, String, Option<String>)>,
  component_entries: Vec<CustomComponentEntry>,
  layout: Option<CustomLayoutConfig>,
  diagnostics: Vec<TdDiagnostic>,
}

#[query_derived(TypedownDatabase)]
pub struct CustomComponentContractResult<'db> {
  entries: Vec<CustomComponentTyp>,
}

#[query_derived(TypedownDatabase)]
pub struct CustomComponentCheckResult<'db> {
  diagnostics: Vec<TdDiagnostic>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomComponentTyp {
  pub name: String,
  pub source: String,
  // None means props were not declared in the contract: skip prop validation
  pub props: Option<Vec<CustomComponentProp>>,
  // Named slots (excluding default)
  pub slots: Vec<String>,
  // If set, the component is deprecated with this message
  pub deprecated: Option<String>,
  // Resource declaration: maps field names to extraction sources
  pub resource: Option<BTreeMap<String, ResourceFieldSource>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResourceFieldKind {
  Slot,
  Prop,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceFieldSource {
  pub kind: ResourceFieldKind,
  pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomComponentProp {
  pub name: String,
  pub typ_name: String,
  pub required: bool,
  pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CustomComponentEntry {
  Dir { path: String },
  Explicit { name: String, source: String },
}

#[query_derived(TypedownDatabase)]
pub struct FileAstResult<'db> {
  #[id]
  handle: FileHandle,
  project: Project,
  file: File,
  ast: ProjectRedNode,
  diagnostics: Vec<TdDiagnostic>,
}

#[query_derived(TypedownDatabase)]
pub struct SchemaAstResults<'db> {
  files: BTreeMap<PathBuf, FileAstResult<'db>>,
}

#[query_derived(TypedownDatabase)]
pub struct TypecheckResult<'db> {
  diagnostics: Vec<TdDiagnostic>,
}

#[query_derived(TypedownDatabase)]
pub struct ResolveResult<'db> {
  diagnostics: Vec<TdDiagnostic>,
}

#[query_derived(TypedownDatabase)]
pub struct TypResult<'db> {
  typ: Option<TdTypEnum<'db>>,
  diagnostics: Vec<TdDiagnostic>,
}

#[query_derived(TypedownDatabase)]
pub struct InstantiateResult<'db> {
  pub typ: TdTypEnum<'db>,
  pub diagnostics: Vec<TdDiagnostic>,
}

pub struct CallTypResult<'db> {
  pub signature: Option<FuncSignature<'db>>,
  pub diagnostics: Vec<TdDiagnosticKind>,
}

#[query_derived(TypedownDatabase)]
pub struct ResourceResult<'db> {
  pub value: Option<TdObjEnum<'db>>,
  pub diagnostics: Vec<TdDiagnostic>,
}
