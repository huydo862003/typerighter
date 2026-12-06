use crate::db::{
  derived::parse_file::parse_file, derived::typechecker::typecheck::typecheck,
  fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;

#[test]
fn typecheck_literal_typ_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_status.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    r#"state: "draft" should match: {:?}"#,
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_literal_typ_mismatch() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "invalid_status.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result
      .diagnostics(&db)
      .iter()
      .any(|diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::FieldTypMismatch { field, ..}, .. } if field == "state")),
    "state mismatch expected"
  );
}

// Content file using a schema with ? postfix fields should typecheck without errors
#[test]
fn typecheck_content_with_postfix_optional_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "with_postfix_optional.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "content with postfix optional fields should have no errors: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_content_with_pipe_union_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_pipe_union.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "valid pipe union content: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_content_with_pipe_union_invalid() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "invalid_pipe_union.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    !result.diagnostics(&db).is_empty(),
    "invalid pipe union content should have errors"
  );
}

#[test]
fn typecheck_valid_list_sum_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "valid_list_sum.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    r#"string | number should accept "hello": {:?}"#,
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_invalid_list_sum_has_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "invalid_list_sum.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(!result.diagnostics(&db).is_empty(), "should reject true");
}

#[test]
fn typecheck_valid_dict_sum_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "valid_dict_sum.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "dict sum: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_invalid_dict_sum_has_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "invalid_dict_sum.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(!result.diagnostics(&db).is_empty(), "should reject boolean");
}

#[test]
fn typecheck_mixed_union_accepts_string() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "mixed_union_string.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "mixed union string: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_mixed_union_accepts_literal() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "mixed_union_literal.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "mixed union literal: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_mixed_union_accepts_number() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "mixed_union_number.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "mixed union number: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_mixed_union_rejects_bool() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "mixed_union_invalid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(!result.diagnostics(&db).is_empty(), "should reject true");
}

#[test]
fn typecheck_nested_product_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "nested_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "nested valid: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_nested_product_wrong_field_typ() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "nested_wrong_type.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(!result.diagnostics(&db).is_empty(), "should fail");
}

#[test]
fn typecheck_contrived_valid() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "contrived_valid.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "contrived valid: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_contrived_wrong_lit_number() {
  let (db, project, file) =
    load_vault_fixture("typecheck/narrow_vault", "contrived_wrong_literal.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    !result.diagnostics(&db).is_empty(),
    "literal_num: 99 should fail"
  );
}

#[test]
fn typecheck_contrived_missing_required_nested() {
  let (db, project, file) =
    load_vault_fixture("typecheck/narrow_vault", "contrived_missing_required.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    !result.diagnostics(&db).is_empty(),
    "missing required should fail"
  );
}

#[test]
fn typecheck_contrived_mixed_accepts_lit_number() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "contrived_mixed_num.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "mixed num: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_contrived_mixed_accepts_lit_bool() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "contrived_mixed_bool.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "mixed bool: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_fref_narrower_union_field() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "article_fref_status.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "fref narrower: {:?}",
    result.diagnostics(&db)
  );
}
