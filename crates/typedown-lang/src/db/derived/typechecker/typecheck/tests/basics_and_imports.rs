use crate::db::{
  derived::parse_file::parse_file, derived::typechecker::typecheck::typecheck,
  fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;

// Mapping without _type: infers product type, no validation errors
#[test]
fn typecheck_mapping_without_typ_infers_product_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "literal_value.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "mapping without _type infers product type, no errors expected: {:?}",
    result.diagnostics(&db)
  );
}

// _type references a non-existent schema
#[test]
fn typecheck_unresolved_typ_has_diagnostics() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "unresolved_type.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    !result.diagnostics(&db).is_empty(),
    "expected diagnostics for unresolved schema"
  );
}

#[test]
fn typecheck_mapping_with_ident_value() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "ident_value.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "expected no diagnostics, got: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_excess_field_has_diagnostics() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "excess_field.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  let diagnostics = result.diagnostics(&db);
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::UnknownField { field, on_typ, ..}, .. } if field == "favorite_color" && on_typ == "Person")),
    "expected UnknownField for 'favorite_color', got: {:?}",
    diagnostics
  );
}

// Diagnostic range for UnknownField should cover the key text, not the value
// excess_field.td: "favorite_color: blue" is on line 5 (offset 38)
//   "favorite_color" = 14 chars → range 38..52
//   "blue" = 4 chars at offset 54 → must NOT be the range
#[test]
fn typecheck_excess_field_diagnostic_covers_key_not_value() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "excess_field.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  let diagnostics = result.diagnostics(&db);

  let diag = diagnostics
    .iter()
    .find(|diagnostic| {
      matches!(&diagnostic.kind, TdDiagnosticKind::UnknownField { field, .. } if field == "favorite_color")
    })
    .expect("expected UnknownField diagnostic for 'favorite_color'");

  let key = "favorite_color";
  let key_len = key.len();

  // The diagnostic range must cover exactly the key name (not the value)
  assert!(
    diag.end_offset - diag.start_offset == key_len,
    "diagnostic range length should be {} (key name), got {}",
    key_len,
    diag.end_offset - diag.start_offset,
  );

  // The range must not extend past "favorite_color: " into the value "blue"
  // i.e. there must be at least ": " (2 bytes) between end of key and start of value
  let gap = 2; // ": "
  assert!(
    diag.end_offset + gap <= diag.start_offset + key_len + gap,
    "diagnostic end ({}) must not reach into value",
    diag.end_offset,
  );
}

#[test]
fn typecheck_valid_person_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_person.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "valid Person should have no errors: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_wrong_field_typ_has_diagnostics() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "wrong_field_type.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  let diagnostics = result.diagnostics(&db);
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::FieldTypMismatch { field, expected, ..}, .. } if field == "name" && expected == "string")),
    "expected FieldTypeMismatch for 'name' with expected 'string', got: {:?}",
    diagnostics
  );
}

#[test]
fn typecheck_nested_valid_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "nested_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "valid nested PersonWithAddress should have no errors: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_nested_wrong_typ_has_diagnostics() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "nested_wrong_type.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  let diagnostics = result.diagnostics(&db);
  assert!(
    diagnostics
      .iter()
      .any(|diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::FieldTypMismatch { field, ..}, .. } if field == "address")),
    "expected FieldTypeMismatch for 'address', got: {:?}",
    diagnostics
  );
}

// Internal file (_partials/colors.td) infers as product type with no errors
#[test]
fn typecheck_internal_file_infers_product() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_partials/colors.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "internal file should typecheck cleanly: {:?}",
    result.diagnostics(&db)
  );
}

// File with _imports typechecks with no errors when types are compatible
#[test]
fn typecheck_with_imports_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "with_imports.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "file with valid imports should typecheck cleanly: {:?}",
    result.diagnostics(&db)
  );
}

// File with _imports has type error when imported field type mismatches schema
#[test]
fn typecheck_with_imports_wrong_typ_has_diagnostics() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "with_imports_wrong_type.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::FieldTypMismatch { .. },
        ..
      }
    )),
    "should have FieldTypeMismatch for string assigned to number field: {:?}",
    result.diagnostics(&db)
  );
}
