use std::collections::HashMap;
use std::path::PathBuf;

use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::typecheck::typecheck;
use crate::db::types::{File, FileHandle, FileMetadata, Project};
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::make_db;
use crate::tests::utils::typecheck::typecheck_file;

fn typecheck_inline_vault_spans(files: Vec<(&str, &str)>, target_path: &str) -> String {
  let mut db = make_db();
  let root = PathBuf::from("/vault");
  let mut file_map: HashMap<PathBuf, File> = HashMap::new();
  let mut target_file = None;
  let mut target_source = None;

  for (path, content) in &files {
    let full_path = root.join(path);
    let file = File::new(
      &mut db,
      FileHandle::Content(
        full_path.clone(),
        content.to_string(),
        FileMetadata::default(),
      ),
    );
    if *path == target_path {
      target_file = Some(file);
      target_source = Some(*content);
    }
    file_map.insert(full_path, file);
  }

  let target_file = target_file.expect("target_path not found in files");
  let target_source = target_source.expect("target_source not found");
  let project = Project::new(&mut db, root, file_map, None);
  let root_node = parse_file(&db, project, target_file)
    .get()
    .value(&db)
    .ast
    .clone();
  let result = typecheck(&db, root_node).get();
  format_diagnostics(&result.value(&db).diagnostics.clone(), Some(target_source))
}

/* function calls */

#[test]
// providing more args than params emits wrong-arg-count
fn typecheck_should_flag_call_with_too_many_args() {
  let input = "call_too_many_args.td";
  let expected_output = r#"[wrong-arg-count] Wrong number of arguments: expected 0, got 1"#;
  let output = typecheck_file(file!(), "fixture", input);
  assert_eq!(output, expected_output);
}

/* fref diagnostic span */

#[test]
// WrongArgCount diagnostic from fref() highlights the call expression, not the file start
fn typecheck_should_highlight_fref_call_span_for_wrong_arg_count() {
  let source = r#"---
_type: Person
name: fref()
---
"#;
  let expected_output = r#"[wrong-arg-count] 23..30 " fref()": Wrong number of arguments: expected 1, got 0
[field-typ-mismatch] 23..30 " fref()": Field 'name' type mismatch: expected string"#;
  let output = typecheck_inline_vault_spans(
    vec![
      (
        "typedown.yaml",
        r#"version: "1"
vault:
  root_dir: "."
"#,
      ),
      (
        "_types/Person.td",
        r#"---
_type: schema
properties:
  name:
    type: string
---
"#,
      ),
      ("test.td", source),
    ],
    "test.td",
  );
  assert_eq!(output, expected_output);
}
