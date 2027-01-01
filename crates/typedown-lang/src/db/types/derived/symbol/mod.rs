#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use strum::FromRepr;
use typedown_incremental::{query_derived, query_interned};
use typedown_types::path::normalize_path;

use crate::db::TypedownDatabase;
use crate::db::derived::name_resolver::scope::{
  get_builtin_runtime_scope, get_file_runtime_scope, get_project_runtime_scope, parent_scope,
};
use crate::db::types::{File, Project, ProjectRedNode, TdObjEnum};
use crate::syntax::ast::{AstNode, MdLinkReferenceDefinition};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SymbolKind {
  UserDefinedSchema(Project, File),
  UserDefinedResource(Project, File),
  Asset(AssetKind, Project, File),
  BuiltinSchema(BuiltinSchemaKind),
  BuiltinMacro(BuiltinMacroKind),
  BuiltinGlobal(BuiltinGlobalKind),
  FuncParam(Project, File, ProjectRedNode, IStr),
  DocumentHeading(Project, File, ProjectRedNode, String, u8),
  DocumentReferenceLink(Project, File, ProjectRedNode, IStr),
  DocumentBlockId(Project, File, ProjectRedNode, IStr),
  DocumentFootnoteDefinition(Project, File, ProjectRedNode, IStr),
}

impl SymbolKind {
  pub fn is_schema(&self) -> bool {
    matches!(
      self,
      SymbolKind::UserDefinedSchema(_, _) | SymbolKind::BuiltinSchema(_)
    )
  }

  pub fn is_resource(&self) -> bool {
    matches!(self, SymbolKind::UserDefinedResource(_, _))
  }

  pub fn is_asset(&self) -> bool {
    matches!(self, SymbolKind::Asset(_, _, _))
  }

  pub fn is_user_defined(&self) -> bool {
    matches!(
      self,
      SymbolKind::UserDefinedSchema(_, _)
        | SymbolKind::UserDefinedResource(_, _)
        | SymbolKind::Asset(_, _, _)
        | SymbolKind::FuncParam(_, _, _, _)
        | SymbolKind::DocumentHeading(_, _, _, _, _)
        | SymbolKind::DocumentReferenceLink(_, _, _, _)
        | SymbolKind::DocumentBlockId(_, _, _, _)
        | SymbolKind::DocumentFootnoteDefinition(_, _, _, _)
    )
  }

  pub fn is_builtin(&self) -> bool {
    matches!(self, SymbolKind::BuiltinSchema(_))
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr)]
#[repr(u8)]
pub enum AssetKind {
  Pdf = 0,
  Svg = 1,
  Png = 2,
  Jpg = 3,
  Webp = 4,
  UnknownBinary = 5,
}

impl AssetKind {
  pub fn from_extension(ext: &str) -> Option<AssetKind> {
    match ext {
      "pdf" => Some(AssetKind::Pdf),
      "svg" => Some(AssetKind::Svg),
      "png" => Some(AssetKind::Png),
      "jpg" | "jpeg" => Some(AssetKind::Jpg),
      "webp" => Some(AssetKind::Webp),
      _ => None,
    }
  }

  pub fn is_image(&self) -> bool {
    matches!(
      self,
      AssetKind::Png | AssetKind::Jpg | AssetKind::Svg | AssetKind::Webp
    )
  }

  pub fn as_format_str(&self) -> IStr {
    match self {
      AssetKind::Pdf => IStr::constant_format_pdf(),
      AssetKind::Svg => IStr::constant_format_svg(),
      AssetKind::Png => IStr::constant_format_png(),
      AssetKind::Jpg => IStr::constant_format_jpg(),
      AssetKind::Webp => IStr::constant_format_webp(),
      AssetKind::UnknownBinary => IStr::constant_format_unknown(),
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr)]
#[repr(u8)]
pub enum BuiltinMacroKind {
  Fref = 0,
}

impl BuiltinMacroKind {
  pub fn name_str(&self) -> &'static str {
    match self {
      BuiltinMacroKind::Fref => "fref",
    }
  }

  pub fn name_istr(&self) -> IStr {
    match self {
      BuiltinMacroKind::Fref => IStr::constant_fref(),
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr)]
#[repr(u8)]
pub enum BuiltinGlobalKind {
  Vault = 0,
  Icon = 1,
}

impl BuiltinGlobalKind {
  pub fn name_str(&self) -> &'static str {
    match self {
      BuiltinGlobalKind::Vault => "vault",
      BuiltinGlobalKind::Icon => "icon",
    }
  }

  pub fn name_istr(&self) -> IStr {
    match self {
      BuiltinGlobalKind::Vault => IStr::constant_vault(),
      BuiltinGlobalKind::Icon => IStr::constant_icon(),
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr)]
#[repr(u8)]
pub enum BuiltinSchemaKind {
  TypTyp = 0,
  Schema = 1,
  String = 2,
  Number = 3,
  Bool = 4,
  Date = 5,
  DateTime = 6,
  Time = 7,
  List = 8,
  Dict = 9,
  Math = 10,
  SchemaProperty = 11,
  Obj = 12,
  NodeSet = 13,
}

impl BuiltinSchemaKind {
  pub fn name_str(&self) -> &'static str {
    match self {
      BuiltinSchemaKind::TypTyp => "type",
      BuiltinSchemaKind::Schema => "schema",
      BuiltinSchemaKind::String => "string",
      BuiltinSchemaKind::Number => "number",
      BuiltinSchemaKind::Bool => "boolean",
      BuiltinSchemaKind::Date => "date",
      BuiltinSchemaKind::DateTime => "datetime",
      BuiltinSchemaKind::Time => "time",
      BuiltinSchemaKind::List => "list",
      BuiltinSchemaKind::Dict => "dict",
      BuiltinSchemaKind::Math => "math",
      BuiltinSchemaKind::SchemaProperty => "schema_prop",
      BuiltinSchemaKind::Obj => "obj",
      BuiltinSchemaKind::NodeSet => "node_set",
    }
  }

  pub fn name_istr(&self) -> IStr {
    match self {
      BuiltinSchemaKind::TypTyp => IStr::constant_type(),
      BuiltinSchemaKind::Schema => IStr::constant_schema(),
      BuiltinSchemaKind::String => IStr::constant_string(),
      BuiltinSchemaKind::Number => IStr::constant_number(),
      BuiltinSchemaKind::Bool => IStr::constant_boolean(),
      BuiltinSchemaKind::Date => IStr::constant_date(),
      BuiltinSchemaKind::DateTime => IStr::constant_datetime(),
      BuiltinSchemaKind::Time => IStr::constant_time(),
      BuiltinSchemaKind::List => IStr::constant_list(),
      BuiltinSchemaKind::Dict => IStr::constant_dict(),
      BuiltinSchemaKind::Math => IStr::constant_math(),
      BuiltinSchemaKind::SchemaProperty => IStr::constant_schema_prop(),
      BuiltinSchemaKind::Obj => IStr::constant_obj(),
      BuiltinSchemaKind::NodeSet => IStr::constant_node_set(),
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ScopeKind {
  Builtin(Project),
  Project(Project),
  File(Project, File),
  Func(Project, File, ProjectRedNode),
}

#[query_interned(TypedownDatabase)]
pub struct Scope {
  kind: ScopeKind,
}

impl<'db> Scope {
  pub fn project(&self, db: &TypedownDatabase) -> Project {
    match self.value(db).kind.clone() {
      ScopeKind::Builtin(project)
      | ScopeKind::Project(project)
      | ScopeKind::File(project, _)
      | ScopeKind::Func(project, _, _) => project,
    }
  }

  pub fn runtime_scope(&self, db: &'db TypedownDatabase) -> RuntimeScope<'db> {
    match self.value(db).kind {
      ScopeKind::Builtin(project) => get_builtin_runtime_scope(db, project),
      ScopeKind::Project(project) => get_project_runtime_scope(db, project),
      ScopeKind::File(project, file) => get_file_runtime_scope(db, project, file),
      ScopeKind::Func(project, file, _) => {
        let scope = parent_scope(db, *self);
        let parent_static = scope.value(db).value;
        if let Some(parent) = parent_static
          && matches!(parent.value(db).kind, ScopeKind::Func(..))
        {
          panic!(
            "Cannot construct static RuntimeScope<'db> for a nested closure scope. Nested closures require the dynamic defining RuntimeScope<'db> captured when the closure instance was created"
          );
        }
        let parent = get_file_runtime_scope(db, project, file);
        RuntimeScope::new(db, *self, vec![], Some(Box::new(parent)))
      }
    }
  }
}

// Runtime scope for closure evaluation
#[query_derived(TypedownDatabase)]
pub struct RuntimeScope<'db> {
  scope: Scope,
  bindings: Vec<(IStr, TdObjEnum<'db>)>,
  parent: Option<Box<RuntimeScope<'db>>>,
}

impl<'db> RuntimeScope<'db> {
  pub fn lookup(&self, db: &'db TypedownDatabase, name: IStr) -> Option<TdObjEnum<'db>> {
    for (key, value) in &self.value(db).bindings {
      if *key == name {
        return Some(value.clone());
      }
    }
    if let Some(parent) = self.value(db).parent.as_ref() {
      return parent.lookup(db, name);
    }
    None
  }
}

#[query_interned(TypedownDatabase)]
pub struct Symbol {
  kind: SymbolKind,
}

impl Symbol {
  pub fn name(&self, db: &TypedownDatabase) -> IStr {
    match self.value(db).kind.clone() {
      SymbolKind::UserDefinedSchema(_, file)
      | SymbolKind::UserDefinedResource(_, file)
      | SymbolKind::Asset(_, _, file) => IStr::new(
        file
          .value(db)
          .handle
          .path()
          .and_then(|path| path.file_stem())
          .and_then(|stem| stem.to_str())
          .unwrap_or_default(),
      ),
      SymbolKind::BuiltinSchema(kind) => kind.name_istr(),
      SymbolKind::BuiltinMacro(kind) => kind.name_istr(),
      SymbolKind::BuiltinGlobal(kind) => kind.name_istr(),
      SymbolKind::FuncParam(_, _, _, name) => name,
      SymbolKind::DocumentHeading(_, _, _, name, _) => IStr::new(&format!("#{name}")),
      SymbolKind::DocumentBlockId(_, _, _, name) => IStr::new(&format!("^{name}")),
      SymbolKind::DocumentFootnoteDefinition(_, _, _, name) => IStr::new(&format!("[^{name}]")),
      SymbolKind::DocumentReferenceLink(_, _, definition_node, name) => {
        let url = MdLinkReferenceDefinition::cast(definition_node.node)
          .and_then(|definition| definition.url_and_title())
          .map(|(url, _)| url);
        match url {
          Some(url) => IStr::new(&url),
          None => name,
        }
      }
    }
  }

  pub fn definition_id(&self, db: &TypedownDatabase) -> String {
    match self.value(db).kind.clone() {
      SymbolKind::UserDefinedSchema(project, file)
      | SymbolKind::UserDefinedResource(project, file)
      | SymbolKind::Asset(_, project, file) => {
        let root = project.value(db).root_dir.clone();
        let path = file.value(db).handle.path().cloned().unwrap_or_default();
        let relative = path.strip_prefix(&*root).unwrap_or(&path);
        format!("@vault::{}", normalize_path(relative))
      }
      SymbolKind::BuiltinSchema(kind) => format!("@builtin::{}", kind.name_str()),
      SymbolKind::BuiltinMacro(kind) => format!("@builtin::{}", kind.name_str()),
      SymbolKind::BuiltinGlobal(kind) => format!("@builtin::{}", kind.name_str()),
      SymbolKind::FuncParam(project, file, closure, name) => {
        let root = project.value(db).root_dir.clone();
        let path = file.value(db).handle.path().cloned().unwrap_or_default();
        let relative = path.strip_prefix(&*root).unwrap_or(&path);
        let offset = closure.node.start_offset();
        format!("@param::{}:{}:{}", normalize_path(relative), offset, name)
      }
      SymbolKind::DocumentHeading(project, file, definition_node, name, _) => {
        doc_node_id(db, project, file, &definition_node, "heading", &name)
      }
      SymbolKind::DocumentReferenceLink(project, file, definition_node, name) => doc_node_id(
        db,
        project,
        file,
        &definition_node,
        "link_ref",
        name.as_str(),
      ),
      SymbolKind::DocumentBlockId(project, file, definition_node, name) => doc_node_id(
        db,
        project,
        file,
        &definition_node,
        "block_id",
        name.as_str(),
      ),
      SymbolKind::DocumentFootnoteDefinition(project, file, definition_node, name) => doc_node_id(
        db,
        project,
        file,
        &definition_node,
        "footnote",
        name.as_str(),
      ),
    }
  }
}

fn doc_node_id(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &ProjectRedNode,
  prefix: &str,
  name: &str,
) -> String {
  let root = project.value(db).root_dir.clone();
  let path = file.value(db).handle.path().cloned().unwrap_or_default();
  let relative = path.strip_prefix(&*root).unwrap_or(&path);
  let offset = node.node.start_offset();
  format!(
    "@{prefix}::{}:{}:{}",
    normalize_path(relative),
    offset,
    name
  )
}

#[query_derived(TypedownDatabase)]
pub struct ProjectSchemaResult<'db> {
  members: BTreeMap<String, Symbol>,
}

#[query_derived(TypedownDatabase)]
pub struct MembersResult<'db> {
  members: BTreeMap<IStr, Symbol>,
}
