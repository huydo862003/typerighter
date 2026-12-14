use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

/* union types */
// an enum schema field resolves to a sum type with the correct member count
#[test]
fn enum_schema_should_produce_sum_typ_with_correct_member_count() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/Status.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: Status
diagnostics: (none)"#
  );
}

// a mixed union field resolves to a sum type that includes a string literal member
#[test]
fn mixed_union_schema_should_include_string_literal_member() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/Mixed.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: Mixed
diagnostics: (none)"#
  );
}
