//! Tracked query to parse a file into an AST

use typedown_incremental::query_derived;

use crate::{
  db::types::FileHandle,
  syntax::{
    green::cache::green_cache,
    parse::ctx::{ParseCtx, ParseResult},
    red::RedNode,
  },
};

use crate::db::TypedownDatabase;
use crate::db::types::{File, FileAstResult, Project, ProjectRedNode};
use typedown_incremental::QueryDatabase;

#[query_derived]
pub fn parse_file<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  file: File,
) -> FileAstResult<'db> {
  let handle = file.handle(db);
  let stream = handle.open();

  if stream.is_err() {
    eprintln!("Failed to open file. Return empty ast");
  }

  let stream = stream.unwrap_or(
    FileHandle::Content(
      handle.path().unwrap().clone(),
      String::new(),
      handle.metadata().clone(),
    )
    .open()
    .unwrap(),
  );

  let cache = green_cache();
  let ctx = ParseCtx::new(stream, cache);
  let ParseResult { diagnostics, ast } = ctx.parse();

  let root = RedNode::new_root(ast.as_node().expect("AST root must be a node").clone());
  FileAstResult::new(
    db,
    file.handle(db).clone(),
    project,
    file,
    ProjectRedNode::new(project, file, root),
    diagnostics,
  )
}

#[cfg(test)]
mod tests;
