use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_evaluate_typ;
use crate::tests::utils::fixture::load_vault_fixture;

/* pipe-syntax union variants */
// pipe-syntax enum fields resolve to correct sum types with optional flattening
#[test]
fn pipe_enum_schema_should_resolve_all_field_variants() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/WithPipeEnum.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema WithPipeEnum
  parent: Object
  fields:
    bare: "high" | "low" | "medium"
    bare_optional: "high" | "low" | "medium" | null
    parens: "archived" | "draft" | "published"
    parens_optional: "archived" | "draft" | "published" | null
    pipe_list: list["backend" | "devops" | "frontend"]
    pipe_list_optional: list["backend" | "devops" | "frontend"] | null
diagnostics: []"#
  );
}
