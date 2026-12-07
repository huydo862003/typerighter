use std::path::{Path, PathBuf};

use lsp_types::{RenameParams, WorkspaceEdit};
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::referee::referee;
use typedown_lang::db::derived::name_resolver::resolution_index::references;
use typedown_lang::db::types::{ProjectRedNode, SymbolKind};
use typedown_lang::db::utils::is_content_file;
use typedown_lang::syntax::ast::AstNode;

use crate::core::analysis::Analysis;
use crate::core::utils::position::lsp_position_to_byte_offset;
use crate::core::utils::uri::uri_to_path;
use crate::lsp::service::rename_symbol::utils::{
  block_id_at_offset, build_workspace_edit, collect_reference_edits, collect_wiki_fragment_edits,
  heading_at_offset, rename_reference_link_label,
};
use crate::lsp::service::utils::symbol::{CursorSymbol, find_symbol_at_cursor, symbol_file_path};

pub fn rename(analysis: &Analysis, params: RenameParams) -> Option<WorkspaceEdit> {
  let db = &analysis.db;
  let project = analysis.project;
  let new_name = params.new_name.trim();

  // Locate the file and offset of the rename request
  let path = uri_to_path(&params.text_document_position.text_document.uri)?;
  let file = *project.files(db).get(&path)?;
  let rope = analysis.file_rope(&path)?;
  let offset = lsp_position_to_byte_offset(&rope, params.text_document_position.position)?;

  if let Some(edit) = rename_reference_link_label(
    db,
    project,
    file,
    &params.text_document_position.text_document.uri,
    &rope,
    offset,
    new_name,
  ) {
    return Some(edit);
  }

  // Rename a heading: update the heading text and all wiki link fragments
  if let Some((symbol, heading_range)) = heading_at_offset(db, project, file, &rope, offset) {
    return rename_heading_or_block_id(analysis, &path, heading_range, symbol, new_name, new_name);
  }

  // Rename a block ID: update the `^id` definition and all wiki link fragments
  if let Some((symbol, id_range)) = block_id_at_offset(db, project, file, &rope, offset) {
    let fragment_text = format!("^{}", new_name);
    return rename_heading_or_block_id(analysis, &path, id_range, symbol, new_name, &fragment_text);
  }

  // Find the renameable symbol at the cursor (fref or ident)
  let rename_symbol = find_symbol_at_cursor(db, project, file, offset)?;

  // Resolve to the underlying symbol
  let symbol = match &rename_symbol {
    CursorSymbol::MdLinkUrl { target_file, .. } => {
      file_symbol(db, project, *target_file).value(db)?
    }
    _ => {
      let syntax = match &rename_symbol {
        CursorSymbol::Fref { call_node } => call_node.syntax().clone(),
        CursorSymbol::Identifier { ident_node } => ident_node.syntax().clone(),
        CursorSymbol::MdLinkUrl { .. } => unreachable!(),
      };
      referee(db, ProjectRedNode::new(project, file, syntax)).value(db)?
    }
  };

  // Builtins cannot be renamed
  if matches!(
    symbol.kind(db),
    SymbolKind::BuiltinMacro(_) | SymbolKind::BuiltinSchema(_)
  ) {
    return None;
  }

  let old_path = symbol_file_path(db, symbol)?;
  let root_dir = get_vault_config(db, project).root_dir(db);

  // Compute new file path and identifier stem based on rename kind
  let (new_path, new_stem) = match &rename_symbol {
    CursorSymbol::Fref { .. } | CursorSymbol::MdLinkUrl { .. } => {
      compute_fref_target(new_name, &root_dir)
    }
    CursorSymbol::Identifier { .. } => compute_ident_target(db, new_name, symbol, &old_path)?,
  };

  // Collect text edits for all references + file rename
  let references = references(db, project, symbol);
  let edits = collect_reference_edits(analysis, &references, &new_stem, &new_path, &root_dir);

  build_workspace_edit(analysis, edits, vec![(old_path, new_path)])
}

/// Build a WorkspaceEdit that renames a heading or block ID in its definition file and
/// updates the fragment text in all wiki links that reference the symbol.
///
/// `def_range` is the LSP range of the definition text to replace.
/// `def_new_text` is what to put in the definition (the new name without `^`).
/// `fragment_new_text` is what goes into wiki link fragment slots (e.g. "^new-id" for block IDs).
fn rename_heading_or_block_id(
  analysis: &Analysis,
  def_path: &Path,
  def_range: lsp_types::Range,
  symbol: typedown_lang::db::types::Symbol,
  def_new_text: &str,
  fragment_new_text: &str,
) -> Option<WorkspaceEdit> {
  let db = &analysis.db;
  let project = analysis.project;

  // Edit for the definition itself
  let definition_edit = lsp_types::TextEdit {
    range: def_range,
    new_text: def_new_text.to_string(),
  };

  // Edits for all wiki link fragment references
  let all_references = references(db, project, symbol);
  let mut edits_by_path = collect_wiki_fragment_edits(analysis, &all_references, fragment_new_text);

  // Merge definition edit into the edits map
  edits_by_path
    .entry(def_path.to_path_buf())
    .or_default()
    .push(definition_edit);

  build_workspace_edit(analysis, edits_by_path, vec![])
}

fn compute_fref_target(new_name: &str, root_dir: &Path) -> (PathBuf, String) {
  let new_path = Path::new(new_name);
  // Check extension on filename only, not the full path (e.g. "v2.0/file" has no extension)
  let has_extension = new_path
    .file_name()
    .and_then(|name| Path::new(name).extension())
    .is_some();
  let absolute = if has_extension {
    root_dir.join(new_name)
  } else {
    root_dir.join(format!("{}.td", new_name))
  };
  let stem = new_path
    .file_stem()
    .and_then(|stem| stem.to_str())
    .unwrap_or(new_name)
    .to_string();
  (absolute, stem)
}

fn compute_ident_target(
  db: &dyn typedown_incremental::QueryDatabase,
  new_name: &str,
  symbol: typedown_lang::db::types::Symbol,
  old_path: &Path,
) -> Option<(PathBuf, String)> {
  let new_path = Path::new(new_name);
  let has_extension = new_path
    .file_name()
    .and_then(|name| Path::new(name).extension())
    .is_some();
  let is_schema = matches!(symbol.kind(db), SymbolKind::UserDefinedSchema(_, _));
  // Schemas must have a content file extension
  if is_schema && has_extension && !is_content_file(new_path) {
    return None;
  }
  let stem = if has_extension {
    new_path
      .file_stem()
      .and_then(|stem| stem.to_str())
      .unwrap_or(new_name)
  } else {
    new_name
  };
  if is_schema && stem.contains('/') {
    return None;
  }
  let filename = if has_extension {
    new_name.to_string()
  } else {
    format!("{}.td", new_name)
  };
  let absolute = old_path.parent()?.join(filename);
  Some((absolute, stem.to_string()))
}

#[cfg(test)]
mod tests {
  use super::rename;
  use crate::core::analysis::Analysis;
  use crate::core::utils::uri::path_to_uri;
  use lsp_types::{
    DocumentChangeOperation, DocumentChanges, Position, RenameParams, ResourceOp,
    TextDocumentIdentifier, TextDocumentPositionParams,
  };
  use ropey::Rope;
  use std::collections::HashMap;
  use std::path::PathBuf;
  use std::sync::{Arc, Condvar, Mutex};
  use typedown_lang::db::types::{File, FileHandle, FileMetadata, Project};
  use typedown_lang::db::{QueryStorage, TypedownDatabase};

  const VAULT_CONFIG: &str = r#"
version: "1"
vault:
  root_dir: "."
"#;
  const SCHEMA_PERSON: &str = r#"---
_type: schema
properties:
  name:
    type: string
  age:
    type: number
---
"#;
  const CONTENT_ALICE: &str = r#"---
_type: Person
name: Alice
age: 30
---
"#;

  fn cursor(content: &str) -> (String, usize) {
    let offset = content
      .find('|')
      .expect("content must have a cursor marker");
    (content.replacen('|', "", 1), offset)
  }

  fn make_params(
    uri: lsp_types::Uri,
    content: &str,
    offset: usize,
    new_name: &str,
  ) -> RenameParams {
    let rope = Rope::from(content);
    let line = rope.char_to_line(offset);
    let character = offset - rope.line_to_char(line);
    RenameParams {
      text_document_position: TextDocumentPositionParams {
        text_document: TextDocumentIdentifier { uri },
        position: Position {
          line: line as u32,
          character: character as u32,
        },
      },
      new_name: new_name.to_string(),
      work_done_progress_params: Default::default(),
    }
  }

  fn setup(content: &str) -> (Analysis, lsp_types::Uri) {
    let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
    let typ_root = root.join("_types");
    let test_path = root.join("file.td");
    let uri = path_to_uri(&test_path, "file");

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };

    let config_file = File::new(
      &db,
      FileHandle::Content(
        root.join("typedown.yaml"),
        VAULT_CONFIG.to_string(),
        FileMetadata::default(),
      ),
    );
    let person_file = File::new(
      &db,
      FileHandle::Content(
        typ_root.join("Person.td"),
        SCHEMA_PERSON.to_string(),
        FileMetadata::default(),
      ),
    );
    let alice_file = File::new(
      &db,
      FileHandle::Content(
        root.join("alice.td"),
        CONTENT_ALICE.to_string(),
        FileMetadata::default(),
      ),
    );
    let editing_file = File::new(
      &db,
      FileHandle::Content(
        test_path.clone(),
        content.to_string(),
        FileMetadata::default(),
      ),
    );

    let files = HashMap::from([
      (root.join("typedown.yaml"), config_file),
      (root.join("_types/Person.td"), person_file),
      (root.join("alice.td"), alice_file),
      (test_path, editing_file),
    ]);

    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
      Arc::new((Mutex::new(1), Condvar::new())),
    );
    (analysis, uri)
  }

  /// Serialize a WorkspaceEdit to a deterministic snapshot string
  fn get_snapshot(edit: &lsp_types::WorkspaceEdit) -> String {
    let mut lines = vec![];
    if let Some(DocumentChanges::Operations(ops)) = &edit.document_changes {
      for op in ops {
        match op {
          DocumentChangeOperation::Edit(doc_edit) => {
            let uri = doc_edit.text_document.uri.as_str();
            let short = uri.rfind("/vault/").map_or(uri, |index| &uri[index..]);
            for edit in &doc_edit.edits {
              if let lsp_types::OneOf::Left(text_edit) = edit {
                let range = &text_edit.range;
                lines.push(format!(
                  "EDIT {} [{}:{}-{}:{}] -> {:?}",
                  short,
                  range.start.line,
                  range.start.character,
                  range.end.line,
                  range.end.character,
                  text_edit.new_text
                ));
              }
            }
          }
          DocumentChangeOperation::Op(ResourceOp::Rename(rename_file)) => {
            let old = rename_file.old_uri.as_str();
            let new = rename_file.new_uri.as_str();
            let old_short = old.rfind("/vault/").map_or(old, |index| &old[index..]);
            let new_short = new.rfind("/vault/").map_or(new, |index| &new[index..]);
            lines.push(format!("RENAME {} -> {}", old_short, new_short));
          }
          _ => {}
        }
      }
    }
    lines.sort();
    lines.join(
      r"
",
    )
  }

  // Rename an identifier in _type position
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
    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };
    let config_file = File::new(
      &db,
      FileHandle::Content(
        root.join("typedown.yaml"),
        VAULT_CONFIG.to_string(),
        FileMetadata::default(),
      ),
    );
    let schema_file = File::new(
      &db,
      FileHandle::Content(
        root.join("_types/Human.td"),
        SCHEMA_PERSON.to_string(),
        FileMetadata::default(),
      ),
    );
    let alice_file = File::new(
      &db,
      FileHandle::Content(
        root.join("alice.td"),
        CONTENT_ALICE.replace("Person", "Human"),
        FileMetadata::default(),
      ),
    );
    let test_file = File::new(
      &db,
      FileHandle::Content(
        root.join("file.td"),
        human_content.clone(),
        FileMetadata::default(),
      ),
    );
    let files = HashMap::from([
      (root.join("typedown.yaml"), config_file),
      (root.join("_types/Human.td"), schema_file),
      (root.join("alice.td"), alice_file),
      (root.join("file.td"), test_file),
    ]);
    let project = Project::new(&db, root.clone(), files, None);
    let analysis2 = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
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

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };
    let files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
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
          &db,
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
          &db,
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
          &db,
          FileHandle::Content(test_path, content.clone(), FileMetadata::default()),
        ),
      ),
    ]);

    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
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

    let edit = rename(&analysis, make_params(uri, &content, offset, "bob.td"))
      .expect("should produce edits");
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

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };
    let files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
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
          &db,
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
          &db,
          FileHandle::Content(target_path, raw.clone(), FileMetadata::default()),
        ),
      ),
    ]);
    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
      Arc::new((Mutex::new(1), Condvar::new())),
    );

    let edit = rename(&analysis, make_params(uri, &raw, offset, "New Heading"))
      .expect("should produce edits");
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
    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };
    let files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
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
          &db,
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
          &db,
          FileHandle::Content(target_path, raw.clone(), FileMetadata::default()),
        ),
      ),
      (
        root.join("source.td"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("source.td"),
            source_content.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
    ]);
    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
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

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };
    let files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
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
          &db,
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
          &db,
          FileHandle::Content(target_path, raw.clone(), FileMetadata::default()),
        ),
      ),
    ]);
    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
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

    let db = TypedownDatabase {
      storage: QueryStorage::default(),
    };
    let files = HashMap::from([
      (
        root.join("typedown.yaml"),
        File::new(
          &db,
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
          &db,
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
          &db,
          FileHandle::Content(target_path, raw.clone(), FileMetadata::default()),
        ),
      ),
      (
        root.join("source.td"),
        File::new(
          &db,
          FileHandle::Content(
            root.join("source.td"),
            source_content.to_string(),
            FileMetadata::default(),
          ),
        ),
      ),
    ]);
    let project = Project::new(&db, root, files, None);
    let analysis = Analysis::new(
      db,
      project,
      Arc::new(HashMap::new()),
      Arc::new(HashMap::new()),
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
}
