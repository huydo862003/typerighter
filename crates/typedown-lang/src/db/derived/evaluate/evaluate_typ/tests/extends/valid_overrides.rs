use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_evaluate_typ;
use crate::tests::utils::fixture::load_local_vault;

/* valid override and narrowing */
// overriding an inherited field's default value is a valid refinement
#[test]
fn extends_with_overridden_default_should_have_no_diagnostics() {
  let (db, project, file) = load_local_vault(file!(), "extends_vault", "_types/NarrowChild.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema NarrowChild
  parent: Parent
  fields:
    name: string
    status: string
diagnostics: []"#
  );
}

// redefining an inherited field with the same type is a valid redundant override
#[test]
fn extends_with_identical_field_typ_should_have_no_diagnostics() {
  // Redefining an inherited field with the same type is silently allowed
  let (db, project, file) = load_local_vault(file!(), "extends_vault", "_types/RedundantChild.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema RedundantChild
  parent: Parent
  fields:
    name: string
    status: string
diagnostics: []"#
  );
}

// narrowing a string field to a string literal is a valid refinement
#[test]
fn extends_with_literal_narrowing_should_have_no_diagnostics() {
  let (db, project, file) =
    load_local_vault(file!(), "extends_vault", "_types/LiteralNarrowChild.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema LiteralNarrowChild
  parent: Parent
  fields:
    name: string
    status: "active"
diagnostics: []"#
  );
}

// narrowing an inherited field to a subschema type is a valid refinement
#[test]
fn extends_with_subschema_field_narrowing_should_have_no_diagnostics() {
  // EntityChild narrows its inherited `entity: Base` field to `entity: Extended`
  // Extended _extends Base so this is a valid refinement
  let (db, project, file) = load_local_vault(file!(), "extends_vault", "_types/EntityChild.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema EntityChild
  parent: EntityParent
  fields:
    entity: Extended
diagnostics: []"#
  );
}
