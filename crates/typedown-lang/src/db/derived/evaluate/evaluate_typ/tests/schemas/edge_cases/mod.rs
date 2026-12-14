use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;

fn render_circular_schemas(caller_file: &str, subdir: &str, file_a: &str, file_b: &str) -> String {
  let (db, project, target_a) = load_local_vault(caller_file, subdir, file_a);
  let suffix_b = file_b.rsplit('/').next().unwrap_or(file_b);
  let target_b = project
    .value(&db)
    .files
    .iter()
    .find(|(path, _)| path.ends_with(suffix_b))
    .map(|(_, file)| *file)
    .unwrap_or_else(|| panic!("file '{file_b}' not found in vault"));
  let result_a = evaluate_typ(
    &db,
    file_symbol(&db, project, target_a)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  let result_b = evaluate_typ(
    &db,
    file_symbol(&db, project, target_b)
      .get()
      .value(&db)
      .value
      .unwrap(),
  )
  .get();
  format!(
    "== {file_a} ==\n{}\n== {file_b} ==\n{}",
    format_typ_result(&db, &result_a),
    format_typ_result(&db, &result_b)
  )
}

/* schema edge cases */
// a schema file with no properties block evaluates to an empty schema
#[test]
fn schema_with_no_properties_should_produce_empty_schema() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/NoProperties.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: NoProperties
diagnostics: (none)"#
  );
}

// a schema with a non-mapping properties value emits at least one diagnostic
#[test]
fn schema_with_wrong_properties_typ_should_emit_diagnostics() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/WrongProperties.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: <none>
diagnostics:
  - [field-typ-mismatch] Field 'properties' type mismatch: expected mapping"#
  );
}

// a schema with a malformed property descriptor emits at least one diagnostic
#[test]
fn schema_with_wrong_property_descriptor_should_emit_diagnostics() {
  let (db, project, file) =
    load_local_vault(file!(), "fixture", "_types/WrongPropertyDescriptor.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: WrongPropertyDescriptor
diagnostics:
  - [unresolved-schema] Cannot resolve type ' nonexistent_type'"#
  );
}

// a schema that declares the same property key twice emits a DuplicateKey diagnostic
#[test]
fn schema_with_duplicate_property_should_emit_duplicate_key_diagnostic() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/DuplicateProperty.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: DuplicateProperty
diagnostics:
  - [duplicate-key] Duplicate key 'name'"#
  );
}

/* circular schema references */
// two schemas that reference each other resolve without diagnostics
#[test]
fn circular_schema_references_should_resolve_without_diagnostics() {
  let output = render_circular_schemas(file!(), "fixture", "_types/SchemaA.td", "SchemaB.td");
  assert_eq!(
    output,
    r#"== _types/SchemaA.td ==
type: SchemaA
diagnostics: (none)
== SchemaB.td ==
type: SchemaB
diagnostics: (none)"#
  );
}
