use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_evaluate_typ;
use crate::tests::utils::fixture::load_vault_fixture;

/* schema default validation */
// a schema with a correctly typed default field has no diagnostics
#[test]
fn schema_with_valid_default_should_have_no_diagnostics() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/DefaultValid.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema DefaultValid
  parent: Object
  fields:
    count: number [default=0]
    status: string [default="draft"]
diagnostics: []"#
  );
}

// default type validation is handled by the typecheck query, not evaluate_typ
#[test]
fn schema_with_mismatched_default_should_defer_validation_to_typecheck() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/DefaultInvalid.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema DefaultInvalid
  parent: Object
  fields:
    status: string [default=123]
diagnostics: []"#
  );
}
