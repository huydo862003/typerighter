use super::utils::*;

#[test]
fn rename_heading_updates_definition() {
  let target_content = r#"---
_type: Person
name: Alice
---

## My |Heading

Some text.
"#;
  let (raw, offset) = cursor(target_content);
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let target_path = root.join("target.td");
  let uri = path_to_uri(&target_path, "file");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let files = HashMap::from_iter([
    (
      root.join("typedown.yaml"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("typedown.yaml"),
          VAULT_CONFIG.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      root.join("_types/Person.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("_types/Person.td"),
          SCHEMA_PERSON.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      target_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(target_path, raw.clone(), FileMetadata::default()),
      ),
    ),
  ]);
  let project = Project::new(&mut db, root, files, None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(HashMap::default()),
    Arc::new(HashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  let edit =
    rename(&analysis, make_params(uri, &raw, offset, "New Heading")).expect("should produce edits");
  let snapshot = get_snapshot(&edit);
  assert!(
    snapshot.contains(r#""New Heading""#),
    "should rename heading text:\n{}",
    snapshot
  );
}

// Renaming a heading also updates all wiki link fragments referencing that heading
#[test]
fn rename_heading_updates_wiki_link_fragments() {
  let source_content = r#"---
_type: Person
name: Alice
---

See [[target#My Heading]] for details.
"#;
  // Rename the heading in target.td
  let target_path = PathBuf::from(if cfg!(windows) {
    "C:\\vault\\target.td"
  } else {
    "/vault/target.td"
  });
  let target_uri = path_to_uri(&target_path, "file");
  let target_content = r#"---
_type: Person
name: Alice
---

## My |Heading

Some paragraph. ^my-block

"#;
  let (raw, offset) = cursor(target_content);

  // Build analysis with this content for target
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let files = HashMap::from_iter([
    (
      root.join("typedown.yaml"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("typedown.yaml"),
          VAULT_CONFIG.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      root.join("_types/Person.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("_types/Person.td"),
          SCHEMA_PERSON.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      target_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(target_path, raw.clone(), FileMetadata::default()),
      ),
    ),
    (
      root.join("source.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("source.td"),
          source_content.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
  ]);
  let project = Project::new(&mut db, root, files, None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(HashMap::default()),
    Arc::new(HashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  let edit = rename(
    &analysis,
    make_params(target_uri, &raw, offset, "New Heading"),
  )
  .expect("should produce edits");
  let snapshot = get_snapshot(&edit);
  assert!(
    snapshot.contains(r#""New Heading""#),
    "should contain new heading text in edits:\n{}",
    snapshot
  );
  assert_eq!(
    snapshot.matches(r#""New Heading""#).count(),
    2,
    "should update both definition and wiki link fragment:\n{}",
    snapshot
  );
}

// Renaming a block ID updates the `^id` definition
#[test]
fn rename_block_id_updates_definition() {
  let target_content = r#"---
_type: Person
name: Alice
---

Some paragraph. ^my-|block

"#;
  let (raw, offset) = cursor(target_content);
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let target_path = root.join("target.td");
  let uri = path_to_uri(&target_path, "file");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let files = HashMap::from_iter([
    (
      root.join("typedown.yaml"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("typedown.yaml"),
          VAULT_CONFIG.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      root.join("_types/Person.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("_types/Person.td"),
          SCHEMA_PERSON.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      target_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(target_path, raw.clone(), FileMetadata::default()),
      ),
    ),
  ]);
  let project = Project::new(&mut db, root, files, None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(HashMap::default()),
    Arc::new(HashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  let edit =
    rename(&analysis, make_params(uri, &raw, offset, "new-block")).expect("should produce edits");
  let snapshot = get_snapshot(&edit);
  assert!(
    snapshot.contains(r#""new-block""#),
    "should rename block ID:\n{}",
    snapshot
  );
}

// Renaming a block ID also updates wiki link fragments referencing it
#[test]
fn rename_block_id_updates_wiki_link_fragments() {
  let source_content = r#"---
_type: Person
name: Alice
---

See [[target#^my-block]] for details.
"#;

  let target_content = r#"---
_type: Person
name: Alice
---

## My Heading

Some paragraph. ^my-|block

"#;
  let (raw, offset) = cursor(target_content);
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let target_path = root.join("target.td");
  let target_uri = path_to_uri(&target_path, "file");

  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let files = HashMap::from_iter([
    (
      root.join("typedown.yaml"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("typedown.yaml"),
          VAULT_CONFIG.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      root.join("_types/Person.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("_types/Person.td"),
          SCHEMA_PERSON.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      target_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(target_path, raw.clone(), FileMetadata::default()),
      ),
    ),
    (
      root.join("source.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("source.td"),
          source_content.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
  ]);
  let project = Project::new(&mut db, root, files, None);
  let analysis = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(HashMap::default()),
    Arc::new(HashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );

  let edit = rename(
    &analysis,
    make_params(target_uri, &raw, offset, "new-block"),
  )
  .expect("should produce edits");
  let snapshot = get_snapshot(&edit);
  assert!(
    snapshot.contains(r#""new-block""#),
    "should rename block ID definition:\n{}",
    snapshot
  );
  assert!(
    snapshot.contains(r#""^new-block""#),
    "should update wiki link fragment with ^ prefix:\n{}",
    snapshot
  );
}

// Rename md link on external URL returns None
