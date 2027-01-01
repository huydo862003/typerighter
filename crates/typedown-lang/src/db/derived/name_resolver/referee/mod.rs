use typedown_incremental::query_derived;
use typedown_types::either::Either;
use typedown_types::istr::IStr;

use crate::syntax::ast::{
  AstNode, CallExpr, IdentLit, MdFootnoteRef, MdReferenceLink, MdWikiLink, StringLit,
  WikiLinkFragment,
};
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;

use crate::db::TypedownDatabase;
use crate::db::derived::get_vault_config::get_vault_config;
use crate::db::derived::name_resolver::file_symbol::{MaybeSymbol, file_symbol};
use crate::db::derived::name_resolver::members::members;
use crate::db::derived::name_resolver::scope::{parent_scope, scope};
use crate::db::types::{File, Project, ProjectRedNode, Scope, ScopeKind};
use crate::db::utils::{find_file_by_resource_name, resolve_fref_path, slugify};

#[query_derived(TypedownDatabase)]
pub fn referee<'db>(db: &'db TypedownDatabase, project_node: ProjectRedNode) -> MaybeSymbol {
  let node = project_node.node.clone();
  let node = match IdentLit::cast_or_recover(node) {
    Either::Left(ident) => {
      if let Some(name) = ident.value()
        && name != IStr::constant_kw_null()
        && name != IStr::constant_kw_true()
        && name != IStr::constant_kw_false()
      {
        return resolve_ident(db, project_node, name);
      }
      ident.syntax().clone()
    }
    Either::Right(node) => node,
  };
  let node = match CallExpr::cast_or_recover(node) {
    Either::Left(_) => return resolve_call(db, project_node),
    Either::Right(node) => node,
  };
  let node = match MdReferenceLink::cast_or_recover(node) {
    Either::Left(ref_link) => {
      let label = ref_link.label();
      if !label.is_empty() {
        return resolve_ident(db, project_node, IStr::new(&format!("@link_ref:{label}")));
      }
      ref_link.syntax().clone()
    }
    Either::Right(node) => node,
  };
  match node.kind() {
    SyntaxKind::MdWikiLink => {
      if let Some(wiki_link) = MdWikiLink::cast(node) {
        return resolve_wiki_link(db, project_node.project, project_node.file, &wiki_link);
      }
    }
    SyntaxKind::MdFootnoteRef => {
      if let Some(footnote_ref) = MdFootnoteRef::cast(node) {
        let label = footnote_ref.label();
        if !label.is_empty() {
          return resolve_ident(db, project_node, IStr::new(&format!("@footnote:{label}")));
        }
      }
    }
    _ => {}
  }
  MaybeSymbol::new(db, None)
}

fn resolve_ident(db: &TypedownDatabase, project_node: ProjectRedNode, name: IStr) -> MaybeSymbol {
  if is_dot_rhs(&project_node.node) {
    return MaybeSymbol::new(db, None);
  }
  let mut current_scope = scope(db, project_node);
  loop {
    let result = members(db, current_scope);
    if let Some(symbol) = result.value(db).members.get(&name) {
      return MaybeSymbol::new(db, Some(*symbol));
    }
    match parent_scope(db, current_scope).value(db).value {
      Some(parent) => current_scope = parent,
      None => return MaybeSymbol::new(db, None),
    }
  }
}

fn resolve_call(db: &TypedownDatabase, project_node: ProjectRedNode) -> MaybeSymbol {
  let Some(call) = CallExpr::cast(project_node.node.clone()) else {
    return MaybeSymbol::new(db, None);
  };
  let Some(callee) = call.callee() else {
    return MaybeSymbol::new(db, None);
  };
  let Some(callee_ident) = IdentLit::cast(callee.syntax().clone()) else {
    return MaybeSymbol::new(db, None);
  };
  if callee_ident.value().as_ref().map(|value| value.as_str()) != Some("fref") {
    return MaybeSymbol::new(db, None);
  }
  let args = call.args();
  let Some(first_arg) = args.first() else {
    return MaybeSymbol::new(db, None);
  };
  let Some(string_lit) = StringLit::cast(first_arg.syntax().clone()) else {
    return MaybeSymbol::new(db, None);
  };
  if string_lit.is_interpolated() {
    return MaybeSymbol::new(db, None);
  }
  let path: String = string_lit
    .fragments()
    .filter_map(|fragment| match fragment {
      Either::Left(string) => Some(string.into_string()),
      _ => None,
    })
    .collect();
  if path.is_empty() {
    return MaybeSymbol::new(db, None);
  }
  let project = project_node.project;
  let root_dir = &get_vault_config(db, project).value(db).root_dir;
  let file_dir = project_node
    .file
    .value(db)
    .handle
    .path()
    .and_then(|path| path.parent().map(|diagnostic| diagnostic.to_path_buf()))
    .unwrap_or_else(|| root_dir.clone());
  let target_path = resolve_fref_path(&path, &file_dir, root_dir);
  match target_path.and_then(|path| project.value(db).files.get(&path).copied()) {
    Some(target_file) => file_symbol(db, project, target_file),
    None => MaybeSymbol::new(db, None),
  }
}

fn resolve_wiki_link(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  wiki_link: &MdWikiLink,
) -> MaybeSymbol {
  let resource_name = wiki_link.resource_name();
  let fragment = wiki_link.parsed_fragment();

  let target_file = if resource_name.is_empty() {
    file
  } else {
    let Some(target_file) = find_file_by_resource_name(db, project, resource_name.as_str()) else {
      return MaybeSymbol::new(db, None);
    };
    target_file
  };

  match fragment {
    None => file_symbol(db, project, target_file),
    Some(WikiLinkFragment::Heading(heading)) => {
      let key = IStr::new(&format!("@heading:{}", slugify(&heading)));
      let target_scope = Scope::new(db, ScopeKind::File(project, target_file));
      match members(db, target_scope)
        .value(db)
        .members
        .get(&key)
        .copied()
      {
        Some(symbol) => MaybeSymbol::new(db, Some(symbol)),
        None => MaybeSymbol::new(db, None),
      }
    }
    Some(WikiLinkFragment::BlockId(block_id)) => {
      let key = IStr::new(&format!("@block_id:{block_id}"));
      let target_scope = Scope::new(db, ScopeKind::File(project, target_file));
      match members(db, target_scope)
        .value(db)
        .members
        .get(&key)
        .copied()
      {
        Some(symbol) => MaybeSymbol::new(db, Some(symbol)),
        None => MaybeSymbol::new(db, None),
      }
    }
  }
}

// Returns true if `node` is the right-hand operand of a dot binary expression
fn is_dot_rhs(node: &RedNode) -> bool {
  let Some(parent) = node.parent() else {
    return false;
  };
  if parent.kind() != SyntaxKind::BinaryExpr {
    return false;
  }
  let dot_op = parent
    .children()
    .find(|child| child.kind() == SyntaxKind::YamlOp && child.text() == ".");
  match dot_op {
    Some(op) => node.start_offset() > op.start_offset(),
    None => false,
  }
}

#[cfg(test)]
mod tests;
