use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::evaluate::render_evaluate_typ;
use crate::tests::utils::fixture::load_vault_fixture;

use super::super::utils::render_circular_schemas;

/* schema edge cases */
// a schema file with no properties block evaluates to an empty schema
#[test]
fn schema_with_no_properties_should_produce_empty_schema() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/NoProperties.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema NoProperties
  parent: Object
  fields: []
diagnostics: []"#
  );
}

// a schema with a non-mapping properties value emits at least one diagnostic
#[test]
fn schema_with_wrong_properties_typ_should_emit_diagnostics() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/WrongProperties.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ: none
diagnostics:
  field-typ-mismatch [30..32]: Field 'properties' type mismatch: expected mapping"#
  );
}

// a schema with a malformed property descriptor emits at least one diagnostic
#[test]
fn schema_with_wrong_property_descriptor_should_emit_diagnostics() {
  let (db, project, file) =
    load_vault_fixture("evaluate/my_vault", "_types/WrongPropertyDescriptor.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema WrongPropertyDescriptor
  parent: Object
  fields: []
diagnostics:
  unresolved-schema [48..64]: Cannot resolve type ' nonexistent_type'"#
  );
}

// a schema that declares the same property key twice emits a DuplicateKey diagnostic
#[test]
fn schema_with_duplicate_property_should_emit_duplicate_key_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/DuplicateProperty.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let output = render_evaluate_typ(&db, symbol);
  assert_eq!(
    output,
    r#"typ:
  schema DuplicateProperty
  parent: Object
  fields:
    name: string
diagnostics:
  duplicate-key [67..79]: Duplicate key 'name'"#
  );
}

/* circular schema references */
// two schemas that reference each other resolve without diagnostics
#[test]
fn circular_schema_references_should_resolve_without_diagnostics() {
  let output = render_circular_schemas("evaluate/my_vault", "_types/SchemaA.td", "SchemaB.td");
  assert_eq!(
    output,
    r#"== _types/SchemaA.td ==
typ:
  schema SchemaA
  parent: Object
  fields:
    itemsB: list[SchemaB] | null
    title: string
diagnostics: []
== SchemaB.td ==
typ:
  schema SchemaB
  parent: Object
  fields:
    itemsA: list[SchemaA] | null
    name: string
diagnostics: []"#
  );
}
