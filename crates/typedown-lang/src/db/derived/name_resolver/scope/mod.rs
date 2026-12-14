use typedown_incremental::{query_derived, query_interned};

use crate::db::TypedownDatabase;
use crate::db::types::{File, Project, ProjectRedNode, RuntimeScope, Scope, ScopeKind};
use crate::syntax::syntax_kind::SyntaxKind;

#[query_interned(TypedownDatabase)]
pub struct MaybeScope {
  pub value: Option<Scope>,
}

#[query_derived(TypedownDatabase)]
pub fn scope<'db>(db: &'db TypedownDatabase, project_node: ProjectRedNode) -> Scope {
  let project = project_node.project;
  let file = project_node.file;

  // Walk successively up to find the closest closure and return file symbol once reaching root
  let mut current = project_node.node.parent();
  while let Some(parent) = current {
    if parent.kind() == SyntaxKind::ClosureExpr {
      return Scope::new(
        db,
        ScopeKind::Func(project, file, ProjectRedNode::new(project, file, parent)),
      );
    }
    current = parent.parent();
  }

  Scope::new(db, ScopeKind::File(project, file))
}

#[query_derived(TypedownDatabase)]
pub fn parent_scope<'db>(db: &'db TypedownDatabase, scope: Scope) -> MaybeScope {
  match scope.value(db).kind.clone() {
    ScopeKind::Builtin(_) => MaybeScope::new(db, None),
    ScopeKind::Project(project) => {
      MaybeScope::new(db, Some(Scope::new(db, ScopeKind::Builtin(project))))
    }
    ScopeKind::File(project, _) => {
      MaybeScope::new(db, Some(Scope::new(db, ScopeKind::Project(project))))
    }
    ScopeKind::Func(_project, _file, value) => {
      MaybeScope::new(db, Some(self::scope(db, value).get()))
    }
  }
}

#[query_derived(TypedownDatabase)]
pub fn get_builtin_runtime_scope<'db>(
  db: &'db TypedownDatabase,
  project: Project,
) -> RuntimeScope<'db> {
  RuntimeScope::new(
    db,
    Scope::new(db, ScopeKind::Builtin(project)),
    vec![],
    None,
  )
}

#[query_derived(TypedownDatabase)]
pub fn get_project_runtime_scope<'db>(
  db: &'db TypedownDatabase,
  project: Project,
) -> RuntimeScope<'db> {
  let parent = get_builtin_runtime_scope(db, project).get();
  RuntimeScope::new(
    db,
    Scope::new(db, ScopeKind::Project(project)),
    vec![],
    Some(Box::new(parent)),
  )
}

#[query_derived(TypedownDatabase)]
pub fn get_file_runtime_scope<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  file: File,
) -> RuntimeScope<'db> {
  let parent = get_project_runtime_scope(db, project).get();
  RuntimeScope::new(
    db,
    Scope::new(db, ScopeKind::File(project, file)),
    vec![],
    Some(Box::new(parent)),
  )
}

#[cfg(test)]
mod tests;
