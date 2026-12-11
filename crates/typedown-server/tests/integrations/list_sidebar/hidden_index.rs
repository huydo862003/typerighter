use std::path::PathBuf;

use typedown_lang::db::{QueryStorage, TypedownDatabase};

use super::utils::{get_sidebar_paths_for_vault, make_vault};

#[test]
fn list_sidebar_should_hide_only_index_file_and_keep_siblings_visible() {
  // people/index.td is hidden but alice and bob have no _ssg - they remain visible
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let vault = PathBuf::from("/vault_hidden_index");
  let files = make_vault(
    &mut db,
    &vault,
    &[
      (
        "root.td",
        r#"---
_label: "Root"
---
"#,
      ),
      (
        "people/index.td",
        r#"---
_label: "People"
_ssg:
  show_in_sidebar: false
---
"#,
      ),
      (
        "people/alice.td",
        r#"---
_label: "Alice"
---
"#,
      ),
      (
        "people/bob.td",
        r#"---
_label: "Bob"
---
"#,
      ),
    ],
  );
  let paths = get_sidebar_paths_for_vault(&mut db, &vault, files);

  assert!(
    paths.iter().any(|path| path.contains("root")),
    "root.td should be visible: {paths:?}"
  );
  assert!(
    !paths.iter().any(|path| path == "people/index.td"),
    "people/index.td should be hidden: {paths:?}"
  );
  assert!(
    paths.iter().any(|path| path.contains("alice")),
    "people/alice.td should still be visible: {paths:?}"
  );
  assert!(
    paths.iter().any(|path| path.contains("bob")),
    "people/bob.td should still be visible: {paths:?}"
  );
}

#[test]
fn list_sidebar_should_keep_nested_subdirectories_visible_when_index_hidden() {
  // people/index.td hidden; alice and hemingway have no _ssg so they remain visible
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let vault = PathBuf::from("/vault_nested_hidden");
  let files = make_vault(
    &mut db,
    &vault,
    &[
      (
        "root.td",
        r#"---
_label: "Root"
---
"#,
      ),
      (
        "people/index.td",
        r#"---
_ssg:
  show_in_sidebar: false
---
"#,
      ),
      (
        "people/alice.td",
        r#"---
_label: "Alice"
---
"#,
      ),
      (
        "people/authors/hemingway.td",
        r#"---
_label: "Hemingway"
---
"#,
      ),
      (
        "notes/note.td",
        r#"---
_label: "Note"
---
"#,
      ),
    ],
  );
  let paths = get_sidebar_paths_for_vault(&mut db, &vault, files);

  assert!(
    !paths.iter().any(|path| path == "people/index.td"),
    "people/index.td should be hidden: {paths:?}"
  );
  assert!(
    paths.iter().any(|path| path.contains("alice")),
    "people/alice.td should be visible: {paths:?}"
  );
  assert!(
    paths.iter().any(|path| path.contains("hemingway")),
    "people/authors/hemingway.td should be visible: {paths:?}"
  );
  assert!(
    paths.iter().any(|path| path.contains("notes")),
    "notes should still be visible: {paths:?}"
  );
}

#[test]
fn list_sidebar_should_hide_nested_index_independently_of_parent_and_siblings() {
  // people/index.td visible, people/internal/index.td hidden
  // people/alice.td visible; people/internal/secret.td hidden
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let vault = PathBuf::from("/vault_nested_partial");
  let files = make_vault(
    &mut db,
    &vault,
    &[
      (
        "people/index.td",
        r#"---
_label: "People"
---
"#,
      ),
      (
        "people/alice.td",
        r#"---
_label: "Alice"
---
"#,
      ),
      (
        "people/internal/index.td",
        r#"---
_ssg:
  show_in_sidebar: false
---
"#,
      ),
      (
        "people/internal/secret.td",
        r#"---
_label: "Secret"
---
"#,
      ),
    ],
  );
  let paths = get_sidebar_paths_for_vault(&mut db, &vault, files);

  assert!(
    paths.iter().any(|path| path.contains("alice")),
    "alice should be visible: {paths:?}"
  );
  assert!(
    paths.iter().any(|path| path == "people/index.td"),
    "people/index.td should be visible: {paths:?}"
  );
  // internal/index.td is hidden but secret.td has no _ssg so it remains visible
  assert!(
    !paths.iter().any(|path| path == "people/internal/index.td"),
    "people/internal/index.td should be hidden: {paths:?}"
  );
  assert!(
    paths.iter().any(|path| path.contains("secret")),
    "people/internal/secret.td should be visible (no _ssg): {paths:?}"
  );
}

#[test]
fn list_sidebar_should_not_cascade_hidden_index_to_child_files() {
  // people/index.td is hidden but alice.td has no _ssg - alice should still appear
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let vault = PathBuf::from("/vault_no_cascade");
  let files = make_vault(
    &mut db,
    &vault,
    &[
      (
        "people/index.td",
        r#"---
_label: "People"
_ssg:
  show_in_sidebar: false
---
"#,
      ),
      (
        "people/alice.td",
        r#"---
_label: "Alice"
---
"#,
      ),
    ],
  );
  let paths = get_sidebar_paths_for_vault(&mut db, &vault, files);

  assert!(
    !paths.iter().any(|path| path == "people/index.td"),
    "people/index.td should be hidden: {paths:?}"
  );
  assert!(
    paths.iter().any(|path| path == "people/alice.td"),
    "people/alice.td should still be visible when only the index is hidden: {paths:?}"
  );
}
