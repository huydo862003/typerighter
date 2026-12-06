use crate::db::{
  derived::parse_file::parse_file, derived::typechecker::typecheck::typecheck,
  fixtures::load_vault_fixture,
};

#[test]
fn typecheck_schema_missing_properties_has_diagnostics() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "schema_missing_properties.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  let diagnostics = result.diagnostics(&db);
  // properties is optional: a schema without it is valid
  assert!(
    diagnostics.is_empty(),
    "schema without properties should have no errors, got: {:?}",
    diagnostics
  );
}

#[test]
fn typecheck_schema_with_list_typ_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/WithListType.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "schema with list[string]: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_circular_schema_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/CircularA.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "circular schema: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_with_bare_user_typ_ref() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/WithBareRef.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "bare ref: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_with_self_ref() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/SelfRef.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "self ref: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_with_list_of_user_typ_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/WithRefList.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "list[Person]: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_circular_content_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "circular_ref.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "circular ref: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_simple_props_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/SimpleProps.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "simple props: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_with_optional_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/WithOptional.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let root_node = root_node;
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "optional: {:?}",
    result.diagnostics(&db)
  );
}

// Schema using ? postfix (e.g. string?, date?) should parse as T | null
#[test]
fn typecheck_schema_with_postfix_optional_no_errors() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/WithPostfixOptional.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "postfix optional schema: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_with_pipe_union_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/WithPipeUnion.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "pipe union schema: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_with_explicit_typ_tag_no_errors() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/WithExplicitTypeTag.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "explicit type tag: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_with_union_typ_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/WithUnion.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "union: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_with_nested_typ_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/WithNestedType.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "nested type: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_with_lit_typ_no_errors() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/WithLiteralType.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "literal type: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_properties_not_mapping_has_errors() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/PropertiesNotMapping.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    !result.diagnostics(&db).is_empty(),
    "non-mapping properties should error"
  );
}

#[test]
fn typecheck_schema_missing_properties_field() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "_types/MissingProperties.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  // properties is optional: a schema without it is valid
  assert!(
    result.diagnostics(&db).is_empty(),
    "schema without properties should have no errors: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_prop_descriptor_extra_field_no_typecheck_errors() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/PropDescriptorExtraField.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    result.diagnostics(&db).is_empty(),
    "extra fields: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn typecheck_schema_prop_descriptor_missing_typ_has_errors() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "_types/PropDescriptorMissingType.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result = typecheck(&db, root_node);
  assert!(
    !result.diagnostics(&db).is_empty(),
    "missing type in prop descriptor should error"
  );
}
