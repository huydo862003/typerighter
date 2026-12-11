use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_evaluate_typ;
use crate::tests::utils::fixture::load_vault_fixture;

/* union types */
// an enum schema field resolves to a sum type with the correct member count
#[test]
fn enum_schema_should_produce_sum_typ_with_correct_member_count() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Status.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema Status
  parent: Object
  fields:
    status: "archived" | "draft" | "published"
diagnostics: []"#
  );
}

// a mixed union field resolves to a sum type that includes a string literal member
#[test]
fn mixed_union_schema_should_include_string_literal_member() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Mixed.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema Mixed
  parent: Object
  fields:
    value: "draft" | boolean | number
diagnostics: []"#
  );
}
