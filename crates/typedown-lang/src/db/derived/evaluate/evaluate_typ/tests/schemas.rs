use super::helpers::make_db;
use crate::db::types::{BuiltinSchemaKind, Symbol, SymbolKind, TdTypEnum};
use crate::db::{
  derived::evaluate::evaluate_typ::evaluate_typ, derived::get_builtin_typs::get_schema_meta_typ,
  derived::name_resolver::file_symbol::file_symbol, fixtures::load_vault_fixture,
};
use crate::syntax::diagnostic::*;

#[test]
fn evaluate_typ_builtin_schema_returns_schema_typ() {
  let db = make_db();
  let symbol = Symbol::new(&db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::Schema));
  let result = evaluate_typ(&db, symbol);
  assert!(result.typ(&db) == Some(TdTypEnum::from(get_schema_meta_typ(&db))));
  assert!(result.diagnostics(&db).is_empty());
}

#[test]
fn evaluate_user_defined_schema_returns_schema_typ() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Person.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(result.typ(&db).unwrap().is_td_schema_typ());
}

#[test]
fn evaluate_user_defined_schema_has_declared_fields() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Person.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  let typ = result.typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  assert!(schema.fields(&db).contains_key("name"));
  assert!(schema.fields(&db).contains_key("age"));
}

// Schema where property types use the explicit `!type` tag: `type: !type string`
#[test]
fn evaluate_schema_with_explicit_typ_tag() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/PersonExplicitType.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "{:?}",
    result.diagnostics(&db)
  );
  let typ = result.typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  assert!(schema.fields(&db).contains_key("name"));
  assert!(schema.fields(&db).contains_key("age"));
}

#[test]
fn evaluate_typ_no_properties_returns_empty_schema() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/NoProperties.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  let typ = result.typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  assert!(schema.fields(&db).is_empty());
}

#[test]
fn evaluate_typ_wrong_properties_typ_has_diagnostics() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/WrongProperties.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  assert!(!evaluate_typ(&db, symbol).diagnostics(&db).is_empty());
}

#[test]
fn evaluate_typ_wrong_property_descriptor_has_diagnostics() {
  let (db, project, file) =
    load_vault_fixture("evaluate/my_vault", "_types/WrongPropertyDescriptor.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  assert!(!evaluate_typ(&db, symbol).diagnostics(&db).is_empty());
}

#[test]
fn evaluate_typ_duplicate_property_has_diagnostic() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/DuplicateProperty.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let diagnostics = evaluate_typ(&db, symbol).diagnostics(&db);
  assert!(
    diagnostics.iter().any(
      |diagnostic| matches!(diagnostic, TdDiagnostic { kind: TdDiagnosticKind::DuplicateKey { key, ..}, .. } if key == "name")
    ),
    "expected DuplicateKey diagnostic for 'name': {diagnostics:?}"
  );
}

#[test]
fn evaluate_typ_schema_with_valid_default_fixture() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/DefaultValid.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "valid default fixture should have no diagnostics: {:?}",
    result.diagnostics(&db)
  );
  assert!(result.typ(&db).is_some());
}

// Default type validation is now handled by the typecheck query, not evaluate_typ
#[test]
fn evaluate_typ_schema_with_mismatched_default_fixture() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/DefaultInvalid.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "default validation moved to typecheck: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn evaluate_typ_list_field_in_schema() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/WithListField.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "{:?}",
    result.diagnostics(&db)
  );
  let typ = result.typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  assert!(schema.fields(&db).contains_key("tags"));
  assert!(schema.fields(&db).contains_key("scores"));
}

#[test]
fn evaluate_typ_circular_schema_references() {
  let (db, project, file_a) = load_vault_fixture("evaluate/my_vault", "_types/SchemaA.td");
  let symbol_a = file_symbol(&db, project, file_a).value(&db).unwrap();
  assert!(evaluate_typ(&db, symbol_a).diagnostics(&db).is_empty());
  let file_b = project
    .files(&db)
    .iter()
    .find(|(path, _)| path.ends_with("SchemaB.td"))
    .map(|(_, file)| *file)
    .unwrap();
  let symbol_b = file_symbol(&db, project, file_b).value(&db).unwrap();
  assert!(evaluate_typ(&db, symbol_b).diagnostics(&db).is_empty());
}
