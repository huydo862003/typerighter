use super::fixtures::*;
use std::path::PathBuf;

// Cursor on [[Note]] returns all wiki link references to that note's file symbol
#[test]
fn references_on_wiki_link_finds_all_wiki_link_refs() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let file1_path = root.join("note1.td");
  let file2_path = root.join("note2.td");

  let _file1_content = r#"---
_type: Person
name: Alice
---

See [[note2]] here.
"#;
  let file2_content = r#"---
_type: Person
name: Bob
---

Also see [[note2]] again.
"#;
  let (content, offset) = cursor(
    r#"---
_type: Person
name: Alice
---

See [[no|te2]] here.
"#,
  );

  let (analysis, uri) = setup_with_files(
    file1_path.clone(),
    vec![
      (file1_path, content.clone()),
      (file2_path.clone(), file2_content.to_string()),
    ],
  );

  let params = make_params(uri, &content, offset, false);
  let locations = find_references(&analysis, params).expect("should find wiki link references");
  // Both file1 and file2 reference note2 via wiki link
  assert!(
    locations.len() >= 2,
    "should find at least 2 wiki link references, got: {locations:?}"
  );
}

// Cursor on [[Note#Heading]] finds all wiki link references to that heading symbol
#[test]
fn references_on_wiki_link_with_heading_fragment_finds_heading_refs() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let source_path = root.join("source.td");
  let target_path = root.join("target.td");

  let target_content = r#"---
_type: Person
name: Alice
---

## My Heading

Some text.
"#;

  let (content, offset) = cursor(
    r#"---
_type: Person
name: Alice
---

See [[target#My |Heading]] for details.
"#,
  );

  let (analysis, uri) = setup_with_files(
    source_path.clone(),
    vec![
      (source_path, content.clone()),
      (target_path, target_content.to_string()),
    ],
  );

  let params = make_params(uri, &content, offset, false);
  let locations = find_references(&analysis, params).expect("should find heading references");
  assert!(
    !locations.is_empty(),
    "should find at least one reference to the heading"
  );
}

// Cursor on a heading definition finds all wiki link references to it
#[test]
fn references_on_heading_definition_finds_wiki_link_refs() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let target_path = root.join("target.td");
  let source_path = root.join("source.td");

  let (target_content, offset) = cursor(
    r#"---
_type: Person
name: Alice
---

## My |Heading

Some text.
"#,
  );

  let source_content = r#"---
_type: Person
name: Alice
---

See [[target#My Heading]] for details.
"#;

  let (analysis, uri) = setup_with_files(
    target_path.clone(),
    vec![
      (target_path, target_content.clone()),
      (source_path, source_content.to_string()),
    ],
  );

  let params = make_params(uri, &target_content, offset, false);
  let locations = find_references(&analysis, params).expect("should find references to heading");
  assert!(
    !locations.is_empty(),
    "should find wiki link references to the heading definition"
  );
}

// Cursor on [[Note#^blockid]] finds all wiki link references to that block ID
#[test]
fn references_on_wiki_link_with_block_id_fragment_finds_block_id_refs() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let source_path = root.join("source.td");
  let target_path = root.join("target.td");

  let target_content = r#"---
_type: Person
name: Alice
---

Some paragraph. ^my-block

"#;

  let (content, offset) = cursor(
    r#"---
_type: Person
name: Alice
---

See [[target#^my-|block]] for details.
"#,
  );

  let (analysis, uri) = setup_with_files(
    source_path.clone(),
    vec![
      (source_path, content.clone()),
      (target_path, target_content.to_string()),
    ],
  );

  let params = make_params(uri, &content, offset, false);
  let locations = find_references(&analysis, params).expect("should find block ID references");
  assert!(
    !locations.is_empty(),
    "should find at least one reference to the block ID"
  );
}
