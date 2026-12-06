use super::fixtures::*;
use lsp_types::{Position, Range};
use std::path::PathBuf;

// Cursor on _type: Person in a content file finds all usages
#[test]
fn references_on_typ_ident_finds_all_usages() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let content_raw = r#"---
_type: Per|son
name: Alice
---
"#;
  let (content, offset) = cursor(content_raw);
  let (analysis, uri) = setup(test_path, &content);
  let params = make_params(uri, &content, offset, false);
  let locations = find_references(&analysis, params).expect("should find references");
  // alice.td, bob.td, file.td all have _type: Person, sorted by URI
  assert_eq!(
    locations.len(),
    3,
    "should find exactly 3 references, got: {:?}",
    locations
      .iter()
      .map(|location| location.uri.as_str())
      .collect::<Vec<_>>()
  );
  assert!(
    locations[0].uri.as_str().contains("alice"),
    "first should be alice.td"
  );
  assert!(
    locations[1].uri.as_str().contains("bob"),
    "second should be bob.td"
  );
  assert!(
    locations[2].uri.as_str().contains("file"),
    "third should be file.td"
  );
  // All point to "Person" on line 1, col 7-13
  for location in &locations {
    assert_eq!(
      location.range.start,
      Position {
        line: 1,
        character: 7
      }
    );
    assert_eq!(
      location.range.end,
      Position {
        line: 1,
        character: 13
      }
    );
  }
  // declaration is not included when include_declaration is false
  assert!(
    !locations
      .iter()
      .any(|location| location.uri.as_str().contains("Person.td"))
  );
}

// include_declaration appends the schema definition file, pointing to its _type value
#[test]
fn references_with_include_declaration_adds_definition() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let content_raw = r#"---
_type: Per|son
name: Alice
---
"#;
  let (content, offset) = cursor(content_raw);
  let (analysis, uri) = setup(test_path, &content);
  let params = make_params(uri, &content, offset, true);
  let locations = find_references(&analysis, params).expect("should find references");
  let declaration = locations
    .iter()
    .find(|location| location.uri.as_str().contains("Person.td"))
    .expect("should include Person.td declaration");
  // Declaration always points to top of file
  assert_eq!(declaration.range, Range::default());
}

// Cursor on a builtin ident returns None, builtins have no user references
#[test]
fn references_on_builtin_ident_returns_none() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let schema_path = root.join("_types/Person.td");
  let schema_raw = r#"---
_type: sc|hema
properties:
  name:
    type: string
---
"#;
  let (schema_content, offset) = cursor(schema_raw);
  let (analysis, uri) = setup(schema_path, &schema_content);
  let params = make_params(uri, &schema_content, offset, false);
  let result = find_references(&analysis, params);
  assert!(
    result.is_none(),
    "builtin schema ident should have no references"
  );
}

// Cursor on a plain string value returns None, does not fall back to file_symbol
#[test]
fn references_on_plain_value_returns_none() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let (content, offset) = cursor(
    r#"---
_type: Person
name: Ali|ce
---
"#,
  );
  let (analysis, uri) = setup(test_path, &content);
  let params = make_params(uri, &content, offset, false);
  let result = find_references(&analysis, params);
  assert!(
    result.is_none(),
    "plain string value should have no references"
  );
}

// Exact range: the reference location covers just the identifier text
#[test]
fn references_ident_range_covers_identifier() {
  let root = PathBuf::from(if cfg!(windows) { "C:\\vault" } else { "/vault" });
  let test_path = root.join("file.td");
  let (content, offset) = cursor(
    r#"---
_type: Per|son
name: Alice
---
"#,
  );
  let (analysis, uri) = setup(test_path, &content);
  let params = make_params(uri.clone(), &content, offset, false);
  let locations = find_references(&analysis, params).expect("should find references");
  // Find the location in file.td itself
  let own_location = locations
    .iter()
    .find(|location| location.uri == uri)
    .expect("should have a location in file.td");
  // "Person" is on line 1, columns 7-13
  assert_eq!(own_location.range.start.line, 1);
  assert_eq!(own_location.range.start.character, 7);
  assert_eq!(own_location.range.end.line, 1);
  assert_eq!(own_location.range.end.character, 13);
}
