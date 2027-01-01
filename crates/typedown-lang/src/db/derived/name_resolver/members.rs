use std::collections::BTreeMap;

use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use super::file_document_symbols::file_document_symbols;
use crate::db::TypedownDatabase;
use crate::db::derived::get_vault_config::get_vault_config;
use crate::db::derived::name_resolver::builtin_scope::builtin_scope;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::derived::name_resolver::scope::parent_scope;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{File, MembersResult, Project, Scope, ScopeKind, Symbol, SymbolKind};
use crate::db::utils::{is_content_file, is_typ_file, slugify};
use crate::syntax::ast::{AstNode, ClosureExpr, StringLit};
use typedown_types::either::Either;

// Schema-only members for server-side schema lookup
#[query_derived(TypedownDatabase)]
pub fn schema_members<'db>(db: &'db TypedownDatabase, project: Project) -> MembersResult<'db> {
  let config = get_vault_config(db, project);
  let config_value = config.value(db);
  let root_dir = &config_value.root_dir;
  let project_value = project.value(db);
  let project_files = &project_value.files;

  let mut members = BTreeMap::new();
  for (path, file) in project_files {
    if !path.starts_with(root_dir) || !is_typ_file(path) {
      continue;
    }
    if let Some(symbol) = file_symbol(db, project, *file).value(db).value {
      let name = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
      members.insert(IStr::new(name), symbol);
    }
  }

  MembersResult::new(db, members)
}

#[query_derived(TypedownDatabase)]
pub fn members<'db>(db: &'db TypedownDatabase, scope: Scope) -> MembersResult<'db> {
  match scope.value(db).kind.clone() {
    ScopeKind::Builtin(_) => MembersResult::new(db, builtin_scope(db).value(db).members.clone()),
    ScopeKind::File(project, file) => {
      let mut members = BTreeMap::new();

      if let Some(symbol) = file_symbol(db, project, file).value(db).value {
        let name = file
          .value(db)
          .handle
          .path()
          .and_then(|path| path.file_stem())
          .and_then(|string| string.to_str())
          .unwrap_or_default()
          .to_string();

        if !name.is_empty() {
          members.insert(IStr::new(&name), symbol);
        }

        // self resolves to the file's own resource symbol
        members.insert(IStr::constant_kw_self(), symbol);
      }

      members.extend(collect_document_symbols(db, project, file));

      // Resolve _imports aliases into the file scope
      resolve_import_members(db, project, file, &mut members);

      MembersResult::new(db, members)
    }
    ScopeKind::Project(project) => {
      let project_value = project.value(db);
      let project_files = &project_value.files;

      let mut members = BTreeMap::new();

      for (path, file) in project_files {
        if !is_content_file(path) {
          continue;
        }
        if let Some(symbol) = file_symbol(db, project, *file).value(db).value {
          let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default();
          members.insert(IStr::new(name), symbol);
        }
      }

      MembersResult::new(db, members)
    }
    ScopeKind::Func(project, file, value) => {
      let func = value.node.clone();
      let closure = ClosureExpr::cast(func).expect("expected ClosureExpr");
      let mut members = BTreeMap::new();

      if let Some(params) = closure.params() {
        let param_idents: Vec<_> = match params {
          Either::Left(param_list) => param_list.params().collect(),
          Either::Right(ident) => vec![ident],
        };

        for ident in param_idents {
          if let Some(name) = ident.value()
            && name != IStr::constant_kw_self()
          {
            let symbol = Symbol::new(
              db,
              SymbolKind::FuncParam(project, file, value.clone(), name.clone()),
            );
            members.insert(name, symbol);
          }
        }
      }

      MembersResult::new(db, members)
    }
  }
}

// Collect all members visible at a scope by walking up the scope chain
// Inner scopes shadow outer scopes
pub fn all_visible_members(db: &TypedownDatabase, start: Scope) -> BTreeMap<IStr, Symbol> {
  let mut result = BTreeMap::new();
  let mut current = Some(start);

  // Walk from outermost to innermost so inner scopes shadow outer
  let mut chain = Vec::new();
  while let Some(scope) = current {
    chain.push(scope);
    current = parent_scope(db, scope).value(db).value;
  }

  for scope in chain.into_iter().rev() {
    for (name, symbol) in members(db, scope).value(db).members.iter() {
      result.insert(name.clone(), *symbol);
    }
  }

  result
}

fn collect_document_symbols(
  db: &TypedownDatabase,
  project: Project,
  file: File,
) -> BTreeMap<IStr, Symbol> {
  file_document_symbols(db, project, file)
    .iter()
    .filter_map(|symbol| {
      let key = match symbol.value(db).kind {
        SymbolKind::DocumentHeading(_, _, _, ref name, _) => {
          format!("@heading:{}", slugify(name))
        }
        SymbolKind::DocumentBlockId(_, _, _, ref id) => format!("@block_id:{id}"),
        SymbolKind::DocumentFootnoteDefinition(_, _, _, ref label) => {
          format!("@footnote:{label}")
        }
        SymbolKind::DocumentReferenceLink(_, _, _, ref label) => {
          format!("@link_ref:{label}")
        }
        _ => return None,
      };
      Some((IStr::new(&key), *symbol))
    })
    .collect()
}

// Extract _imports from a file's frontmatter and register each alias as a member
fn resolve_import_members(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  members: &mut BTreeMap<IStr, Symbol>,
) {
  let root_node = parse_file(db, project, file).value(db).ast.clone();
  let entries = root_node.mapping_entries();
  let Some(entries) = entries else { return };
  let Some((_, imports_node)) = entries
    .iter()
    .find(|(key, _)| *key == IStr::constant_builtin_imports())
  else {
    return;
  };
  let Some(import_entries) = imports_node.mapping_entries() else {
    return;
  };

  let config = get_vault_config(db, project);
  let root_dir = config.value(db).root_dir.clone();

  for (alias, path_node) in import_entries {
    let Some(path) =
      StringLit::cast(path_node.node.clone()).and_then(|string| string.plain_value())
    else {
      continue;
    };
    let target_path = root_dir.join(path.as_str());
    let Some(&target_file) = project.value(db).files.get(&target_path) else {
      continue;
    };
    let symbol = file_symbol(db, project, target_file);
    if let Some(symbol) = symbol.value(db).value {
      members.insert(alias, symbol);
    }
  }
}
