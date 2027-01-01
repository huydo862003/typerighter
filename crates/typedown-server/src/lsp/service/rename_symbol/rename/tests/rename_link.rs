use super::utils::*;
use lsp_types::{DocumentChangeOperation, DocumentChanges, ResourceOp};

#[test]
fn rename_fref_snapshot() {
  let (raw, offset) = cursor(
    r#"---
_type: Person
friend: fref("./|alice.td")
---
"#,
  );
  let (analysis, uri) = setup(&raw);
  let edit =
    rename(&analysis, make_params(uri, &raw, offset, "bob")).expect("should produce edits");
  let snapshot = get_snapshot(&edit);

  assert!(
    snapshot.contains("EDIT"),
    r"should have text edits:
{}",
    snapshot
  );
  assert!(
    snapshot.contains("RENAME"),
    r"should have file rename:
{}",
    snapshot
  );
  assert!(
    snapshot.contains("bob"),
    r"edits should reference new name:
{}",
    snapshot
  );
}

// Edits are ordered: text edits before file renames
#[test]
fn rename_edits_before_renames() {
  let (raw, offset) = cursor(
    r#"---
_type: Person
friend: fref("./|alice.td")
---
"#,
  );
  let (analysis, uri) = setup(&raw);
  let edit =
    rename(&analysis, make_params(uri, &raw, offset, "bob")).expect("should produce edits");

  if let Some(DocumentChanges::Operations(ops)) = &edit.document_changes {
    let mut seen_rename = false;
    for op in ops {
      match op {
        DocumentChangeOperation::Edit(_) => {
          assert!(!seen_rename, "text edit found after file rename");
        }
        DocumentChangeOperation::Op(ResourceOp::Rename(_)) => {
          seen_rename = true;
        }
        _ => {}
      }
    }
    assert!(seen_rename, "should have a file rename");
  }
}

// Simulates rename Person->Human, then Human->Person by rebuilding the analysis with the first rename's edits applied

#[test]
fn rename_produces_correct_file_rename() {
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

  let rename_ops: Vec<_> = edit
    .document_changes
    .as_ref()
    .and_then(|document_changes| match document_changes {
      DocumentChanges::Operations(ops) => Some(ops),
      _ => None,
    })
    .unwrap()
    .iter()
    .filter_map(|op| match op {
      DocumentChangeOperation::Op(ResourceOp::Rename(rename)) => Some(rename),
      _ => None,
    })
    .collect();

  assert_eq!(rename_ops.len(), 1, "should have exactly 1 file rename");
  let rename_op = rename_ops[0];
  assert!(
    rename_op.old_uri.as_str().contains("Person.td"),
    "old URI should contain Person.td: {:?}",
    rename_op.old_uri.as_str()
  );
  assert!(
    rename_op.new_uri.as_str().contains("Human.td"),
    "new URI should contain Human.td: {:?}",
    rename_op.new_uri.as_str()
  );
}

// Cursor on a non-renameable position returns None

#[test]
fn rename_md_link_renames_file_and_updates_refs() {
  let (raw, offset) = cursor(
    r#"---
_type: Person
name: "Test"
---

[see alice](ali|ce.td)
"#,
  );
  let (analysis, uri) = setup(&raw);
  let edit = rename(&analysis, make_params(uri, &raw, offset, "bob.td"))
    .expect("should produce edits for md link rename");
  let snapshot = get_snapshot(&edit);

  assert!(
    snapshot.contains("RENAME"),
    "should have file rename:\n{}",
    snapshot
  );
  assert!(
    snapshot.contains("bob.td"),
    "file rename should target bob.td:\n{}",
    snapshot
  );
  // The md link URL should be updated
  assert!(
    snapshot.contains("EDIT"),
    "should have text edits:\n{}",
    snapshot
  );
}

// Rename via markdown image URL
#[test]
fn rename_md_image_renames_file() {
  let (raw, offset) = cursor(
    r#"---
_type: Person
name: "Test"
---

![photo](ali|ce.td)
"#,
  );
  let (analysis, uri) = setup(&raw);
  let edit = rename(&analysis, make_params(uri, &raw, offset, "bob.td"))
    .expect("should produce edits for md image rename");
  let snapshot = get_snapshot(&edit);

  assert!(
    snapshot.contains("RENAME"),
    "should have file rename:\n{}",
    snapshot
  );
  assert!(
    snapshot.contains("bob.td"),
    "should rename to bob.td:\n{}",
    snapshot
  );
}

// Rename via md link also updates fref references to the same file
#[test]
fn rename_md_link_also_updates_fref_refs() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let content_raw = r#"---
_type: Person
friend: fref("./alice.td")
---

[see alice](ali|ce.td)
"#;
  let (content, offset) = cursor(content_raw);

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
      root.join("alice.td"),
      File::new(
        &mut db,
        FileHandle::Content(
          root.join("alice.td"),
          CONTENT_ALICE.to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      test_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(test_path, content.clone(), FileMetadata::default()),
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
  let uri = path_to_uri(
    &PathBuf::from(if cfg!(windows) {
      "C:\\vault\\file.td"
    } else {
      "/vault/file.td"
    }),
    "file",
  );

  let edit =
    rename(&analysis, make_params(uri, &content, offset, "bob.td")).expect("should produce edits");
  let snapshot = get_snapshot(&edit);

  // Should update both the fref("alice.td") and [see alice](alice.td)
  let edit_count = snapshot.matches("EDIT").count();
  assert!(
    edit_count >= 2,
    "should update both fref and md link, got {} edits:\n{}",
    edit_count,
    snapshot
  );
  assert!(
    snapshot.contains("RENAME"),
    "should rename file:\n{}",
    snapshot
  );
}

// Renaming a heading updates the heading text in the definition file

#[test]
fn rename_md_link_external_url_returns_none() {
  let (raw, offset) = cursor(
    r#"---
_type: Person
name: "Test"
---

[external](https://exam|ple.com)
"#,
  );
  let (analysis, uri) = setup(&raw);
  assert!(
    rename(&analysis, make_params(uri, &raw, offset, "new")).is_none(),
    "external URL should not be renameable"
  );
}
