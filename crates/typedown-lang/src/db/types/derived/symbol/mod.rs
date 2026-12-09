use std::collections::BTreeMap;

use strum::FromRepr;
use typedown_incremental::{StableCompare, query_derived, query_interned};
use typedown_types::path::normalize_path;

use crate::db::TypedownDatabase;
use crate::db::derived::name_resolver::scope::{
  get_builtin_runtime_scope, get_file_runtime_scope, get_project_runtime_scope, parent_scope,
};
use crate::db::types::{File, Project, ProjectRedNode, TdObjEnum, TdRuntimeObj};
use crate::syntax::ast::AstNode;
use typedown_incremental::{
  Decodable, Decoder, Encodable, Encoder, QueryDatabase, StableHash, StableHasher,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash, StableCompare)]
pub enum SymbolKind {
  UserDefinedSchema(Project, File),
  UserDefinedResource(Project, File),
  Asset(AssetKind, Project, File),
  BuiltinSchema(BuiltinSchemaKind),
  BuiltinMacro(BuiltinMacroKind),
  BuiltinGlobal(BuiltinGlobalKind),
  FuncParam(Project, File, ProjectRedNode, String),
  DocumentHeading(Project, File, ProjectRedNode, String, u8),
  DocumentReferenceLink(Project, File, ProjectRedNode, String),
  DocumentBlockId(Project, File, ProjectRedNode, String),
  DocumentFootnoteDefinition(Project, File, ProjectRedNode, String),
}

#[derive(FromRepr)]
#[repr(u8)]
enum SymbolKindTag {
  UserDefinedSchema = 0,
  UserDefinedResource = 1,
  BuiltinSchema = 2,
  BuiltinMacro = 3,
  Asset = 4,
  BuiltinGlobal = 5,
  FnParam = 6,
  DocumentHeading = 7,
  DocumentReferenceLink = 8,
  DocumentBlockId = 9,
  DocumentFootnoteDefinition = 10,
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

impl StableHash for SymbolKind {
  fn stable_hash<DB: QueryDatabase + ?Sized>(&self, db: &DB, hasher: &mut StableHasher) {
    std::mem::discriminant(self).stable_hash(db, hasher);
    match self {
      SymbolKind::UserDefinedSchema(project, file)
      | SymbolKind::UserDefinedResource(project, file) => {
        project.stable_hash(db, hasher);
        file.stable_hash(db, hasher);
      }
      SymbolKind::FuncParam(project, file, closure, name) => {
        project.stable_hash(db, hasher);
        file.stable_hash(db, hasher);
        closure.stable_hash(db, hasher);
        name.stable_hash(db, hasher);
      }
      SymbolKind::DocumentHeading(project, file, definition_node, name, level) => {
        project.stable_hash(db, hasher);
        file.stable_hash(db, hasher);
        definition_node.stable_hash(db, hasher);
        name.stable_hash(db, hasher);
        level.stable_hash(db, hasher);
      }
      SymbolKind::DocumentReferenceLink(project, file, definition_node, name)
      | SymbolKind::DocumentBlockId(project, file, definition_node, name)
      | SymbolKind::DocumentFootnoteDefinition(project, file, definition_node, name) => {
        project.stable_hash(db, hasher);
        file.stable_hash(db, hasher);
        definition_node.stable_hash(db, hasher);
        name.stable_hash(db, hasher);
      }
      SymbolKind::Asset(asset_kind, project, file) => {
        asset_kind.stable_hash(db, hasher);
        project.stable_hash(db, hasher);
        file.stable_hash(db, hasher);
      }
      SymbolKind::BuiltinSchema(kind) => kind.stable_hash(db, hasher),
      SymbolKind::BuiltinMacro(kind) => kind.stable_hash(db, hasher),
      SymbolKind::BuiltinGlobal(kind) => kind.stable_hash(db, hasher),
    }
  }
}

impl Encodable for SymbolKind {
  fn encode(&self, buffer: &mut Vec<u8>, encoder: &mut Encoder) {
    match self {
      SymbolKind::UserDefinedSchema(project, file) => {
        encoder.emit_u8(buffer, SymbolKindTag::UserDefinedSchema as u8);
        project.field_encode(buffer, encoder);
        file.field_encode(buffer, encoder);
      }
      SymbolKind::UserDefinedResource(project, file) => {
        encoder.emit_u8(buffer, SymbolKindTag::UserDefinedResource as u8);
        project.field_encode(buffer, encoder);
        file.field_encode(buffer, encoder);
      }
      SymbolKind::Asset(asset_kind, project, file) => {
        encoder.emit_u8(buffer, SymbolKindTag::Asset as u8);
        asset_kind.encode(buffer, encoder);
        project.field_encode(buffer, encoder);
        file.field_encode(buffer, encoder);
      }
      SymbolKind::BuiltinSchema(kind) => {
        encoder.emit_u8(buffer, SymbolKindTag::BuiltinSchema as u8);
        kind.encode(buffer, encoder);
      }
      SymbolKind::BuiltinMacro(kind) => {
        encoder.emit_u8(buffer, SymbolKindTag::BuiltinMacro as u8);
        kind.encode(buffer, encoder);
      }
      SymbolKind::BuiltinGlobal(kind) => {
        encoder.emit_u8(buffer, SymbolKindTag::BuiltinGlobal as u8);
        kind.encode(buffer, encoder);
      }
      SymbolKind::FuncParam(project, file, closure, name) => {
        encoder.emit_u8(buffer, SymbolKindTag::FnParam as u8);
        project.field_encode(buffer, encoder);
        file.field_encode(buffer, encoder);
        closure.field_encode(buffer, encoder);
        name.encode(buffer, encoder);
      }
      SymbolKind::DocumentHeading(project, file, definition_node, name, level) => {
        encoder.emit_u8(buffer, SymbolKindTag::DocumentHeading as u8);
        project.field_encode(buffer, encoder);
        file.field_encode(buffer, encoder);
        definition_node.field_encode(buffer, encoder);
        name.encode(buffer, encoder);
        encoder.emit_u8(buffer, *level);
      }
      SymbolKind::DocumentReferenceLink(project, file, definition_node, name)
      | SymbolKind::DocumentBlockId(project, file, definition_node, name)
      | SymbolKind::DocumentFootnoteDefinition(project, file, definition_node, name) => {
        let tag = match self {
          SymbolKind::DocumentBlockId(_, _, _, _) => SymbolKindTag::DocumentBlockId,
          SymbolKind::DocumentFootnoteDefinition(_, _, _, _) => {
            SymbolKindTag::DocumentFootnoteDefinition
          }
          _ => SymbolKindTag::DocumentReferenceLink,
        };
        encoder.emit_u8(buffer, tag as u8);
        project.field_encode(buffer, encoder);
        file.field_encode(buffer, encoder);
        definition_node.field_encode(buffer, encoder);
        name.encode(buffer, encoder);
      }
    }
  }
}

impl Decodable for SymbolKind {
  fn decode(data: &mut &[u8], decoder: &Decoder) -> Self {
    let tag = decoder.read_u8(data);
    match SymbolKindTag::from_repr(tag).expect("unknown SymbolKind tag") {
      SymbolKindTag::UserDefinedSchema => SymbolKind::UserDefinedSchema(
        Project::field_decode(data, decoder),
        File::field_decode(data, decoder),
      ),
      SymbolKindTag::UserDefinedResource => SymbolKind::UserDefinedResource(
        Project::field_decode(data, decoder),
        File::field_decode(data, decoder),
      ),
      SymbolKindTag::Asset => SymbolKind::Asset(
        AssetKind::decode(data, decoder),
        Project::field_decode(data, decoder),
        File::field_decode(data, decoder),
      ),
      SymbolKindTag::BuiltinSchema => {
        SymbolKind::BuiltinSchema(BuiltinSchemaKind::decode(data, decoder))
      }
      SymbolKindTag::BuiltinMacro => {
        SymbolKind::BuiltinMacro(BuiltinMacroKind::decode(data, decoder))
      }
      SymbolKindTag::BuiltinGlobal => {
        SymbolKind::BuiltinGlobal(BuiltinGlobalKind::decode(data, decoder))
      }
      SymbolKindTag::FnParam => SymbolKind::FuncParam(
        Project::field_decode(data, decoder),
        File::field_decode(data, decoder),
        ProjectRedNode::field_decode(data, decoder),
        String::decode(data, decoder),
      ),
      SymbolKindTag::DocumentHeading => SymbolKind::DocumentHeading(
        Project::field_decode(data, decoder),
        File::field_decode(data, decoder),
        ProjectRedNode::field_decode(data, decoder),
        String::decode(data, decoder),
        decoder.read_u8(data),
      ),
      SymbolKindTag::DocumentReferenceLink => SymbolKind::DocumentReferenceLink(
        Project::field_decode(data, decoder),
        File::field_decode(data, decoder),
        ProjectRedNode::field_decode(data, decoder),
        String::decode(data, decoder),
      ),
      SymbolKindTag::DocumentBlockId => SymbolKind::DocumentBlockId(
        Project::field_decode(data, decoder),
        File::field_decode(data, decoder),
        ProjectRedNode::field_decode(data, decoder),
        String::decode(data, decoder),
      ),
      SymbolKindTag::DocumentFootnoteDefinition => SymbolKind::DocumentFootnoteDefinition(
        Project::field_decode(data, decoder),
        File::field_decode(data, decoder),
        ProjectRedNode::field_decode(data, decoder),
        String::decode(data, decoder),
      ),
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr, StableCompare)]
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

  pub fn as_format_str(&self) -> &'static str {
    match self {
      AssetKind::Pdf => "pdf",
      AssetKind::Svg => "svg",
      AssetKind::Png => "png",
      AssetKind::Jpg => "jpg",
      AssetKind::Webp => "webp",
      AssetKind::UnknownBinary => "unknown",
    }
  }
}

impl StableHash for AssetKind {
  fn stable_hash<DB: QueryDatabase + ?Sized>(&self, db: &DB, hasher: &mut StableHasher) {
    std::mem::discriminant(self).stable_hash(db, hasher);
  }
}

impl Encodable for AssetKind {
  fn encode(&self, buf: &mut Vec<u8>, encoder: &mut Encoder) {
    encoder.emit_u8(buf, *self as u8);
  }
}

impl Decodable for AssetKind {
  fn decode(data: &mut &[u8], decoder: &Decoder) -> Self {
    let tag = decoder.read_u8(data);
    AssetKind::from_repr(tag).expect("unknown AssetKind tag")
  }
}

#[cfg(test)]
mod tests {
  use super::AssetKind;

  #[test]
  fn is_image_returns_true_for_image_formats() {
    assert!(AssetKind::Png.is_image());
    assert!(AssetKind::Jpg.is_image());
    assert!(AssetKind::Svg.is_image());
    assert!(AssetKind::Webp.is_image());
  }

  #[test]
  fn is_image_returns_false_for_non_image_formats() {
    assert!(!AssetKind::Pdf.is_image());
    assert!(!AssetKind::UnknownBinary.is_image());
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr, StableCompare)]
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
}

impl StableHash for BuiltinMacroKind {
  fn stable_hash<DB: QueryDatabase + ?Sized>(&self, db: &DB, hasher: &mut StableHasher) {
    std::mem::discriminant(self).stable_hash(db, hasher);
  }
}

impl Encodable for BuiltinMacroKind {
  fn encode(&self, buffer: &mut Vec<u8>, encoder: &mut Encoder) {
    encoder.emit_u8(buffer, *self as u8);
  }
}

impl Decodable for BuiltinMacroKind {
  fn decode(data: &mut &[u8], decoder: &Decoder) -> Self {
    let tag = decoder.read_u8(data);
    BuiltinMacroKind::from_repr(tag).expect("unknown BuiltinMacroKind tag")
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr, StableCompare)]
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
}

impl StableHash for BuiltinGlobalKind {
  fn stable_hash<DB: QueryDatabase + ?Sized>(&self, db: &DB, hasher: &mut StableHasher) {
    std::mem::discriminant(self).stable_hash(db, hasher);
  }
}

impl Encodable for BuiltinGlobalKind {
  fn encode(&self, buffer: &mut Vec<u8>, encoder: &mut Encoder) {
    encoder.emit_u8(buffer, *self as u8);
  }
}

impl Decodable for BuiltinGlobalKind {
  fn decode(data: &mut &[u8], decoder: &Decoder) -> Self {
    let tag = decoder.read_u8(data);
    BuiltinGlobalKind::from_repr(tag).expect("unknown BuiltinGlobalKind tag")
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr, StableCompare)]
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
  SchemaProp = 11,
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
      BuiltinSchemaKind::SchemaProp => "schema_prop",
      BuiltinSchemaKind::Obj => "obj",
      BuiltinSchemaKind::NodeSet => "node_set",
    }
  }
}

impl StableHash for BuiltinSchemaKind {
  fn stable_hash<DB: QueryDatabase + ?Sized>(&self, db: &DB, hasher: &mut StableHasher) {
    std::mem::discriminant(self).stable_hash(db, hasher);
  }
}

impl Encodable for BuiltinSchemaKind {
  fn encode(&self, buffer: &mut Vec<u8>, encoder: &mut Encoder) {
    encoder.emit_u8(buffer, *self as u8);
  }
}

impl Decodable for BuiltinSchemaKind {
  fn decode(data: &mut &[u8], decoder: &Decoder) -> Self {
    let tag = decoder.read_u8(data);
    BuiltinSchemaKind::from_repr(tag).expect("unknown BuiltinSchemaKind tag")
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, StableCompare)]
pub enum ScopeKind {
  Builtin(Project),
  Project(Project),
  File(Project, File),
  Func(Project, File, ProjectRedNode),
}

#[derive(FromRepr)]
#[repr(u8)]
enum ScopeKindTag {
  Builtin = 0,
  Project = 1,
  File = 2,
  Func = 3,
}

impl StableHash for ScopeKind {
  fn stable_hash<DB: QueryDatabase + ?Sized>(&self, db: &DB, hasher: &mut StableHasher) {
    std::mem::discriminant(self).stable_hash(db, hasher);
    match self {
      ScopeKind::Builtin(project) => project.stable_hash(db, hasher),
      ScopeKind::Project(project) => project.stable_hash(db, hasher),
      ScopeKind::File(project, file) => {
        project.stable_hash(db, hasher);
        file.stable_hash(db, hasher);
      }
      ScopeKind::Func(project, file, value) => {
        project.stable_hash(db, hasher);
        file.stable_hash(db, hasher);
        value.stable_hash(db, hasher);
      }
    }
  }
}

impl Encodable for ScopeKind {
  fn encode(&self, buffer: &mut Vec<u8>, encoder: &mut Encoder) {
    match self {
      ScopeKind::Builtin(project) => {
        encoder.emit_u8(buffer, ScopeKindTag::Builtin as u8);
        project.field_encode(buffer, encoder);
      }
      ScopeKind::Project(project) => {
        encoder.emit_u8(buffer, ScopeKindTag::Project as u8);
        project.field_encode(buffer, encoder);
      }
      ScopeKind::File(project, file) => {
        encoder.emit_u8(buffer, ScopeKindTag::File as u8);
        project.field_encode(buffer, encoder);
        file.field_encode(buffer, encoder);
      }
      ScopeKind::Func(project, file, value) => {
        encoder.emit_u8(buffer, ScopeKindTag::Func as u8);
        project.field_encode(buffer, encoder);
        file.field_encode(buffer, encoder);
        value.field_encode(buffer, encoder);
      }
    }
  }
}

impl Decodable for ScopeKind {
  fn decode(data: &mut &[u8], decoder: &Decoder) -> Self {
    let tag = decoder.read_u8(data);
    match ScopeKindTag::from_repr(tag).expect("unknown ScopeKind tag") {
      ScopeKindTag::Builtin => ScopeKind::Builtin(Project::field_decode(data, decoder)),
      ScopeKindTag::Project => ScopeKind::Project(Project::field_decode(data, decoder)),
      ScopeKindTag::File => ScopeKind::File(
        Project::field_decode(data, decoder),
        File::field_decode(data, decoder),
      ),
      ScopeKindTag::Func => ScopeKind::Func(
        Project::field_decode(data, decoder),
        File::field_decode(data, decoder),
        ProjectRedNode::field_decode(data, decoder),
      ),
    }
  }
}

#[query_interned]
pub struct Scope {
  kind: ScopeKind,
}

impl<'db> Scope {
  pub fn project(&self, db: &(impl QueryDatabase + ?Sized)) -> Project {
    match self.kind(db) {
      ScopeKind::Builtin(project)
      | ScopeKind::Project(project)
      | ScopeKind::File(project, _)
      | ScopeKind::Func(project, _, _) => project,
    }
  }

  pub fn runtime_scope(&self, db: &'db TypedownDatabase) -> RuntimeScope<'db> {
    match self.kind(db) {
      ScopeKind::Builtin(project) => get_builtin_runtime_scope(db, project),
      ScopeKind::Project(project) => get_project_runtime_scope(db, project),
      ScopeKind::File(project, file) => get_file_runtime_scope(db, project, file),
      ScopeKind::Func(project, file, _) => {
        let scope = parent_scope(db, *self);
        let parent_static = scope.value(db);
        if let Some(parent) = parent_static
          && matches!(parent.kind(db), ScopeKind::Func(..))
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
#[query_derived(no_hash, custom_hash)]
pub struct RuntimeScope<'db> {
  scope: Scope,
  bindings: Vec<(String, TdObjEnum<'db>)>,
  parent: Option<Box<RuntimeScope<'db>>>,
}

impl<'db> StableHash for RuntimeScope<'db> {
  fn stable_hash<DB: QueryDatabase + ?Sized>(&self, db: &DB, hasher: &mut StableHasher) {
    let storage = unsafe { db.storage() };
    let cache_key = (Self::ingredient_start_index(), self.0);
    if let Some(cached) = storage.derived_fingerprints.get(&cache_key) {
      ::std::hash::Hasher::write(hasher, &cached.0);
      return;
    }
    let mut inner_hasher = StableHasher::new();
    // Safety: DB is always TypedownDatabase at runtime
    let td_db = unsafe { &*(db as *const DB as *const TypedownDatabase) };
    runtime_scope_display_string(*self, td_db).stable_hash(db, &mut inner_hasher);
    let fingerprint = typedown_incremental::Fingerprint::from_hasher(inner_hasher);
    storage.derived_fingerprints.insert(cache_key, fingerprint);
    ::std::hash::Hasher::write(hasher, &fingerprint.0);
  }
}

fn runtime_scope_display_string<'db>(
  runtime_scope: RuntimeScope<'db>,
  db: &'db TypedownDatabase,
) -> String {
  let scope_name = match runtime_scope.scope(db).kind(db) {
    ScopeKind::Builtin(_) => "builtin".to_string(),
    ScopeKind::Project(_) => "project".to_string(),
    ScopeKind::File(_, file) => {
      let path = file
        .handle(db)
        .path()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
      format!("file:{path}")
    }
    ScopeKind::Func(_, file, project_node) => {
      let path = file
        .handle(db)
        .path()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
      let offset = project_node.node.start_offset();
      format!("func:{path}:{offset}")
    }
  };
  let bindings_string: Vec<String> = runtime_scope
    .bindings(db)
    .iter()
    .map(|(name, obj)| format!("{}={}", name, obj.to_display_string(db)))
    .collect();
  let parent_string = runtime_scope
    .parent(db)
    .as_ref()
    .map(|parent| runtime_scope_display_string(**parent, db))
    .unwrap_or_default();
  format!(
    "{scope_name}({})>{parent_string}",
    bindings_string.join(",")
  )
}

impl<'db> RuntimeScope<'db> {
  pub fn lookup(
    &self,
    db: &'db (impl QueryDatabase + ?Sized),
    name: &str,
  ) -> Option<TdObjEnum<'db>> {
    for (key, value) in &self.bindings(db) {
      if key == name {
        return Some(value.clone());
      }
    }
    if let Some(parent) = self.parent(db).as_ref() {
      return parent.lookup(db, name);
    }
    None
  }
}

#[query_interned]
pub struct Symbol {
  kind: SymbolKind,
}

impl Symbol {
  pub fn name(&self, db: &TypedownDatabase) -> String {
    match self.kind(db) {
      SymbolKind::UserDefinedSchema(_, file)
      | SymbolKind::UserDefinedResource(_, file)
      | SymbolKind::Asset(_, _, file) => file
        .handle(db)
        .path()
        .and_then(|path| path.file_stem())
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .to_string(),
      SymbolKind::BuiltinSchema(kind) => kind.name_str().to_string(),
      SymbolKind::BuiltinMacro(kind) => kind.name_str().to_string(),
      SymbolKind::BuiltinGlobal(kind) => kind.name_str().to_string(),
      SymbolKind::FuncParam(_, _, _, name) => name,
      SymbolKind::DocumentHeading(_, _, _, name, _) => format!("#{name}"),
      SymbolKind::DocumentBlockId(_, _, _, name) => format!("^{name}"),
      SymbolKind::DocumentFootnoteDefinition(_, _, _, name) => format!("[^{name}]"),
      SymbolKind::DocumentReferenceLink(_, _, definition_node, name) => {
        crate::syntax::ast::MdLinkReferenceDefinition::cast(definition_node.node)
          .and_then(|def| def.url_and_title())
          .map(|(url, _)| url)
          .unwrap_or(name)
      }
    }
  }

  pub fn definition_id(&self, db: &TypedownDatabase) -> String {
    match self.kind(db) {
      SymbolKind::UserDefinedSchema(project, file)
      | SymbolKind::UserDefinedResource(project, file)
      | SymbolKind::Asset(_, project, file) => {
        let root = project.root_dir(db);
        let path = file.handle(db).path().cloned().unwrap_or_default();
        let relative = path.strip_prefix(&*root).unwrap_or(&path);
        format!("@vault::{}", normalize_path(relative))
      }
      SymbolKind::BuiltinSchema(kind) => format!("@builtin::{}", kind.name_str()),
      SymbolKind::BuiltinMacro(kind) => format!("@builtin::{}", kind.name_str()),
      SymbolKind::BuiltinGlobal(kind) => format!("@builtin::{}", kind.name_str()),
      SymbolKind::FuncParam(project, file, closure, name) => {
        let root = project.root_dir(db);
        let path = file.handle(db).path().cloned().unwrap_or_default();
        let relative = path.strip_prefix(&*root).unwrap_or(&path);
        let offset = closure.node.start_offset();
        format!("@param::{}:{}:{}", normalize_path(relative), offset, name)
      }
      SymbolKind::DocumentHeading(project, file, definition_node, name, _) => {
        doc_node_id(db, project, file, &definition_node, "heading", &name)
      }
      SymbolKind::DocumentReferenceLink(project, file, definition_node, name) => {
        doc_node_id(db, project, file, &definition_node, "link_ref", &name)
      }
      SymbolKind::DocumentBlockId(project, file, definition_node, name) => {
        doc_node_id(db, project, file, &definition_node, "block_id", &name)
      }
      SymbolKind::DocumentFootnoteDefinition(project, file, definition_node, name) => {
        doc_node_id(db, project, file, &definition_node, "footnote", &name)
      }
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
  let root = project.root_dir(db);
  let path = file.handle(db).path().cloned().unwrap_or_default();
  let relative = path.strip_prefix(&*root).unwrap_or(&path);
  let offset = node.node.start_offset();
  format!(
    "@{prefix}::{}:{}:{}",
    normalize_path(relative),
    offset,
    name
  )
}

#[query_derived]
pub struct ProjectSchemaResult<'db> {
  members: BTreeMap<String, Symbol>,
}

#[query_derived]
pub struct MembersResult<'db> {
  members: BTreeMap<String, Symbol>,
}
