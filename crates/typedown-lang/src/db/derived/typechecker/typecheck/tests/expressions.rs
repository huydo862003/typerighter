use crate::db::types::{File, FileHandle, FileMetadata, Project};
use crate::db::{
  QueryStorage, TypedownDatabase, derived::parse_file::parse_file,
  derived::typechecker::typecheck::typecheck, fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;
use std::collections::HashMap;
use std::path::PathBuf;

#[test]
fn typecheck_prefix_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "unary_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "unary minus on number should have no errors: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_prefix_wrong_typ() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "unary_wrong_type.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::OperandTypMismatch { .. },
        ..
      }
    )),
    "expected OperandTypeMismatch"
  );
}

#[test]
fn typecheck_binary_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "binary_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "binary addition should have no errors: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_binary_wrong_typ() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "binary_wrong_type.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::OperandTypMismatch { .. },
        ..
      }
    )),
    "expected OperandTypeMismatch"
  );
}

// Binary expression in a schema number field should pass
#[test]
fn typecheck_binary_expr_in_schema_number_field() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "binary_schema_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "age: 10 + 20 should pass: {:?}",
    result.diagnostics(&db)
  );
}

// Binary expression with wrong operand type should fail
#[test]
fn typecheck_binary_expr_wrong_operand_typ() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "binary_schema_wrong_operand.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::OperandTypMismatch { .. },
        ..
      }
    )),
    "1 + true should report operand mismatch"
  );
}

// Binary expression result assigned to wrong field type should fail
#[test]
fn typecheck_binary_expr_wrong_field_typ() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "binary_schema_wrong_field_type.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result
      .diagnostics(&db)
      .iter()
      .any(|diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::FieldTypMismatch { field, ..}, .. } if field == "name")),
    "name: 1 + 2 should report field type mismatch"
  );
}

// Parenthesized expression in schema field should pass
#[test]
fn typecheck_paren_expr_in_schema_field() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "paren_schema_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "age: (10 + 20) * 3 should pass: {:?}",
    result.diagnostics(&db)
  );
}

// Unary expression in schema number field should pass
#[test]
fn typecheck_unary_expr_in_schema_field() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "unary_schema_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "age: -42 should pass: {:?}",
    result.diagnostics(&db)
  );
}

// Nested parenthesized binary: (1 + 2) * (3 + 4) in number field
#[test]
fn typecheck_nested_paren_binary_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "nested_binary_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "(1 + 2) * (3 + 4) should pass: {:?}",
    result.diagnostics(&db)
  );
}

// Nested binary with wrong operand deep inside parens
#[test]
fn typecheck_nested_paren_binary_wrong() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "nested_binary_wrong.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::OperandTypMismatch { .. },
        ..
      }
    )),
    "(1 + true) * 3 should report operand mismatch"
  );
}

// Comparison expression is valid schemaless
#[test]
fn typecheck_comparison_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "comparison_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "1 == 2 should pass: {:?}",
    result.diagnostics(&db)
  );
}

// Logical operators with comparison operands
#[test]
fn typecheck_logical_with_comparisons_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "logical_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "(1 == 2) && (3 == 4) should pass: {:?}",
    result.diagnostics(&db)
  );
}

// Comparison with null should be valid
#[test]
fn typecheck_comparison_null_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "comparison_null.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "1 == null should pass: {:?}",
    result.diagnostics(&db)
  );
}

// null == null should be valid
#[test]
fn typecheck_comparison_null_null_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "comparison_null_null.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "null == null should pass: {:?}",
    result.diagnostics(&db)
  );
}

// Logical operators with non-boolean operands
#[test]
fn typecheck_logical_wrong_operand() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "logical_wrong_operand.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::OperandTypMismatch { .. },
        ..
      }
    )),
    "1 && 2 should report operand mismatch"
  );
}

// Closure referencing self should typecheck
#[test]
fn typecheck_closure_self_ref() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "closure_self_ref.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "closure referencing self.a should pass: {:?}",
    result.diagnostics(&db)
  );
}

// String literal indexing should not produce NotIndexable
#[test]
fn typecheck_string_lit_index_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "str_literal_index.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    !result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::NotIndexable,
        ..
      }
    )),
    "string literal indexing should not be flagged as not indexable: {:?}",
    result.diagnostics(&db)
  );
}

// Providing more args than params is still an error
#[test]
fn typecheck_call_too_many_args_has_wrong_arg_count() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "call_too_many_args.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::WrongArgCount { .. },
        ..
      }
    )),
    "providing more args than params should emit WrongArgCount: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_fref_missing_arg_highlights_call_not_file_start() {
  let source = r#"---
_type: Person
name: fref()
---
"#;
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let root = PathBuf::from("/vault");
  let config_path = root.join("typedown.yaml");
  let schema_path = root.join("_types/Person.td");
  let file_path = root.join("test.td");
  let test_file = File::new(
    &db,
    FileHandle::Content(
      file_path.clone(),
      source.to_string(),
      FileMetadata::default(),
    ),
  );
  let files = HashMap::from([
    (
      config_path.clone(),
      File::new(
        &db,
        FileHandle::Content(
          config_path,
          r#"version: "1"
vault:
  root_dir: "."
"#
          .to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (
      schema_path.clone(),
      File::new(
        &db,
        FileHandle::Content(
          schema_path,
          r#"---
_type: schema
properties:
  name:
    type: string
---
"#
          .to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (file_path, test_file),
  ]);
  let project = Project::new(&db, root, files, None);
  let root_node = parse_file(&db, project, test_file).ast(&db);
  let result = typecheck(&db, root_node);
  let diagnostics = result.diagnostics(&db);
  let diag = diagnostics
    .iter()
    .find(|diagnostic| {
      matches!(
        diagnostic.kind,
        TdDiagnosticKind::WrongArgCount {
          expected: 1,
          got: 0
        }
      )
    })
    .expect("expected WrongArgCount for fref()");
  assert_eq!(
    source[diag.start_offset..diag.end_offset].trim(),
    "fref()",
    "WrongArgCount should highlight fref() call, got {:?}",
    diag
  );
}
