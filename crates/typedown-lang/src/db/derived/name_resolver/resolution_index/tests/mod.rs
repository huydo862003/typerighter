use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::derived::name_resolver::resolution_index::{
  ReferenceKind, references, resolution_index,
};
use crate::tests::utils::fixture::load_local_vault;

/* resolution_index */

// resolution_index finds schema references in a typed content file
#[test]
fn resolution_index_finds_typ_reference() {
  let (db, project, file) = load_local_vault(file!(), "typecheck_vault", "valid_person.td");
  let index = resolution_index(&db, project, file).get();
  // valid_person.td has _type: Person, so "Person" should be in the index
  let definition_ids = index.definition_ids(&db);
  assert!(!definition_ids.is_empty(), "should have symbols");
  // Look up the first symbol by def_id
  let references: Vec<_> = index
    .value(&db)
    .references
    .values()
    .next()
    .cloned()
    .unwrap_or_default();
  assert!(!references.is_empty(), "should have references");
  assert_eq!(references[0].kind, ReferenceKind::Ident);
}

// resolution_index returns empty for a file with no references
#[test]
fn resolution_index_empty_for_untyped() {
  let (db, project, file) = load_local_vault(file!(), "typecheck_vault", "literal_value.td");
  let index = resolution_index(&db, project, file).get();
  assert!(
    index.definition_ids(&db).is_empty(),
    "untyped file with no identifiers should have no symbols"
  );
}

// references finds all files that reference a given schema symbol
#[test]
fn references_finds_usages_across_files() {
  let (db, project, _) = load_local_vault(file!(), "typecheck_vault", "valid_person.td");
  // Get the Person schema symbol
  let schema_files = &project.value(&db).files;
  let person_path = schema_files
    .keys()
    .find(|path| path.to_string_lossy().contains("Person.td"))
    .expect("should have Person.td");
  let person_file = schema_files[person_path];
  let person_symbol = file_symbol(&db, project, person_file)
    .get()
    .value(&db)
    .value
    .expect("Person.td should have a symbol");

  // valid_person.td references Person via _type
  let references = references(&db, project, person_symbol);
  assert!(
    !references.is_empty(),
    "Person should have at least one reference"
  );
}

// resolution_index finds fref references
#[test]
fn resolution_index_finds_fref() {
  let (db, project, file) = load_local_vault(file!(), "narrow_vault", "article_fref_status.td");
  // article_fref_status.td has fref("summary.td") which resolves to a symbol
  let index = resolution_index(&db, project, file).get();
  let all_references: Vec<_> = index
    .value(&db)
    .references
    .values()
    .flat_map(|references| references.iter().cloned())
    .collect();
  assert!(
    all_references.len() >= 2,
    "should have at least 2 references, got {}",
    all_references.len()
  );
  let has_ident = all_references
    .iter()
    .any(|reference| reference.kind == ReferenceKind::Ident);
  let has_fref = all_references
    .iter()
    .any(|reference| reference.kind == ReferenceKind::Fref);
  assert!(has_ident, "should have an Ident reference (Article)");
  assert!(has_fref, "should have a Fref reference");
}

/* get_references */

// get_references filters by symbol
#[test]
fn get_references_filters_correctly() {
  let (db, project, file) = load_local_vault(file!(), "narrow_vault", "article_fref_status.td");
  let index = resolution_index(&db, project, file).get();

  // Get the Article schema symbol
  let schema_files = &project.value(&db).files;
  let article_path = schema_files
    .keys()
    .find(|path| path.to_string_lossy().contains("Article.td"))
    .expect("should have Article.td");
  let article_file = schema_files[article_path];
  let article_symbol = file_symbol(&db, project, article_file)
    .get()
    .value(&db)
    .value
    .expect("Article.td should have a symbol");

  let article_references = index.get_references(&db, article_symbol);
  assert!(
    !article_references.is_empty(),
    "should find Article reference"
  );
  assert_eq!(article_references[0].kind, ReferenceKind::Ident);

  // Fref references summary.td
  let summary_path = schema_files
    .keys()
    .find(|path| path.ends_with("summary.td"))
    .expect("should have summary.td");
  let summary_file = schema_files[summary_path];
  let summary_symbol = file_symbol(&db, project, summary_file)
    .get()
    .value(&db)
    .value
    .expect("summary.td should have a symbol");

  let summary_references = index.get_references(&db, summary_symbol);
  assert!(
    !summary_references.is_empty(),
    "should find summary reference via fref"
  );
  assert_eq!(summary_references[0].kind, ReferenceKind::Fref);
}

/* references - asset */

// references() on an asset symbol finds content files that fref it without panicking
#[test]
fn references_finds_asset_referrers() {
  let (db, project, file) = load_local_vault(file!(), "my_vault", "icon.svg");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("asset should have a symbol");
  let references = references(&db, project, symbol);
  assert!(
    !references.is_empty(),
    "icon.svg is referenced by with_asset_fref.td"
  );
  assert!(
    references
      .iter()
      .any(|reference| reference.kind == ReferenceKind::Fref),
    "should contain a Fref reference from with_asset_fref.td: {references:?}"
  );
}
