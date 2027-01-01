use super::utils::*;

#[test]
fn rename_ident_in_typ_field() {
  let (raw, offset) = cursor(
    r#"---
_type: |Person
name: Alice
---
"#,
  );
  let (analysis, uri) = setup(&raw);
  let edit =
    rename(&analysis, make_params(uri, &raw, offset, "Human")).expect("should produce edits");
  let snapshot = get_snapshot(&edit);

  assert!(snapshot.contains("EDIT"), "should have text edits");
  assert!(snapshot.contains("RENAME"), "should have file rename");
  assert_eq!(
    snapshot.matches("EDIT").count(),
    2,
    r"should have 2 text edits:
{}",
    snapshot
  );
  assert!(
    snapshot
      .lines()
      .filter(|line| line.starts_with("EDIT"))
      .all(|line| line.contains(r#""Human""#)),
    r"all text edits should rename to Human:
{}",
    snapshot
  );
  assert!(
    snapshot.contains("Human.td"),
    r"file rename should use Human.td:
{}",
    snapshot
  );
}

// Rename a fref target

#[test]
fn rename_ident_roundtrip() {
  // First rename: Person -> Human
  let (raw, offset) = cursor(
    r#"---
_type: |Person
name: Alice
---
"#,
  );
  let (analysis, uri) = setup(&raw);
  let edit = rename(&analysis, make_params(uri, &raw, offset, "Human")).expect("first rename");
  let snapshot = get_snapshot(&edit);
  assert!(
    snapshot.contains(r#""Human""#),
    r"first rename:
{}",
    snapshot
  );

  // Apply the rename: rebuild with Human schema and updated content
  let human_content = raw.replace("Person", "Human");
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let config_file = File::new(
    &mut db,
    FileHandle::Content(
      root.join("typedown.yaml"),
      VAULT_CONFIG.to_string(),
      FileMetadata::default(),
    ),
  );
  let schema_file = File::new(
    &mut db,
    FileHandle::Content(
      root.join("_types/Human.td"),
      SCHEMA_PERSON.to_string(),
      FileMetadata::default(),
    ),
  );
  let alice_file = File::new(
    &mut db,
    FileHandle::Content(
      root.join("alice.td"),
      CONTENT_ALICE.replace("Person", "Human"),
      FileMetadata::default(),
    ),
  );
  let test_file = File::new(
    &mut db,
    FileHandle::Content(
      root.join("file.td"),
      human_content.clone(),
      FileMetadata::default(),
    ),
  );
  let files = HashMap::from_iter([
    (root.join("typedown.yaml"), config_file),
    (root.join("_types/Human.td"), schema_file),
    (root.join("alice.td"), alice_file),
    (root.join("file.td"), test_file),
  ]);
  let project = Project::new(&mut db, root.clone(), files, None);
  let analysis2 = Analysis::new(
    Arc::new(db),
    project,
    Arc::new(HashMap::default()),
    Arc::new(HashMap::default()),
    Arc::new((Mutex::new(1), Condvar::new())),
  );
  let uri2 = path_to_uri(&root.join("file.td"), "file");

  // Second rename: Human -> Person (cursor on the first "Human" which is the _type value)
  let (raw2, offset2) = cursor(&human_content.replacen("Human", "|Human", 1));
  let edit2 =
    rename(&analysis2, make_params(uri2, &raw2, offset2, "Person")).expect("second rename");
  let snapshot2 = get_snapshot(&edit2);
  assert!(
    snapshot2.contains(r#""Person""#),
    r"second rename:
{}",
    snapshot2
  );
  assert!(
    snapshot2.contains("Person.td"),
    r"should rename back to Person.td:
{}",
    snapshot2
  );
}

// Verify the file rename operation contains correct old/new URIs

#[test]
fn rename_on_value_returns_none() {
  let (raw, offset) = cursor(
    r#"---
_type: Person
name: |Alice
---
"#,
  );
  let (analysis, uri) = setup(&raw);
  assert!(
    rename(&analysis, make_params(uri, &raw, offset, "Bob")).is_none(),
    "renaming a string value should return None"
  );
}

// Rename via markdown link URL renames the target file and updates all references
