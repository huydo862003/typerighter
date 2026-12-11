use crate::db::derived::parse_file::parse_file;
use crate::db::{
  QueryStorage, TypedownDatabase,
  types::{File, FileHandle, FileMetadata, Project},
};
use crate::syntax::ast::{AstNode, SourceFile};
use crate::tests::utils::fixture::load_fixtures_at;
use std::{collections::HashMap, path::PathBuf};

const FIXTURES_DIR: &str = "src/db/derived/parse_file/tests/fixtures";

/* parse_file */

#[test]
fn parse_file_with_content_handle() {
  let fixtures = load_fixtures_at(FIXTURES_DIR);
  let fixture = fixtures.get("valid.td").expect("missing valid.td fixture");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let project = Project::new(&mut db, PathBuf::from("/"), HashMap::new(), None);

  let file = File::new(
    &mut db,
    FileHandle::Content(
      PathBuf::from("test.td"),
      fixture.contents.clone(),
      FileMetadata::default(),
    ),
  );
  let result = parse_file(&db, project, file);

  assert!(
    SourceFile::cast(result.value(&db).ast.clone().node.clone()).is_some(),
    "AST root should be a SourceFile"
  );

  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    diagnostics.is_empty(),
    "Expected no diagnostics, got: {:?}",
    diagnostics
  );
}

#[test]
fn parse_file_with_path_handle() {
  let fixtures = load_fixtures_at(FIXTURES_DIR);
  let fixture = fixtures.get("valid.td").expect("missing valid.td fixture");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let project = Project::new(&mut db, PathBuf::from("/"), HashMap::new(), None);
  let file = File::new(
    &mut db,
    FileHandle::Path(fixture.path.clone(), FileMetadata::default()),
  );
  let result = parse_file(&db, project, file);

  assert!(
    SourceFile::cast(result.value(&db).ast.clone().node.clone()).is_some(),
    "AST root should be a SourceFile"
  );

  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    diagnostics.is_empty(),
    "Expected no diagnostics, got: {:?}",
    diagnostics
  );
}

#[test]
fn parse_file_without_frontmatter_content_handle() {
  let fixtures = load_fixtures_at(FIXTURES_DIR);
  let fixture = fixtures
    .get("no_frontmatter.td")
    .expect("missing no_frontmatter.td fixture");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let project = Project::new(&mut db, PathBuf::from("/"), HashMap::new(), None);
  let file = File::new(
    &mut db,
    FileHandle::Content(
      PathBuf::from("test.td"),
      fixture.contents.clone(),
      FileMetadata::default(),
    ),
  );
  let result = parse_file(&db, project, file);

  assert!(
    SourceFile::cast(result.value(&db).ast.clone().node.clone()).is_some(),
    "AST should be a SourceFile for file without frontmatter"
  );

  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    diagnostics.is_empty(),
    "No diagnostics expected for file without frontmatter: {:?}",
    diagnostics
  );
}

#[test]
fn parse_file_without_frontmatter_path_handle() {
  let fixtures = load_fixtures_at(FIXTURES_DIR);
  let fixture = fixtures
    .get("no_frontmatter.td")
    .expect("missing no_frontmatter.td fixture");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let project = Project::new(&mut db, PathBuf::from("/"), HashMap::new(), None);
  let file = File::new(
    &mut db,
    FileHandle::Path(fixture.path.clone(), FileMetadata::default()),
  );
  let result = parse_file(&db, project, file);

  assert!(
    SourceFile::cast(result.value(&db).ast.clone().node.clone()).is_some(),
    "AST should be a SourceFile for file without frontmatter"
  );

  let diagnostics = result.value(&db).diagnostics.clone();
  assert!(
    diagnostics.is_empty(),
    "No diagnostics expected for file without frontmatter: {:?}",
    diagnostics
  );
}
