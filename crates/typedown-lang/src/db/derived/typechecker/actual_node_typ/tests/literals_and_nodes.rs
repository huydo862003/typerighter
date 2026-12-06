use super::helpers::{actual_node_typ, is_lit_bool, is_lit_number, is_lit_string, vault_root};
use crate::db::derived::get_builtin_typs::{
  get_func_typ, get_lit_typ, get_schema_meta_typ, get_string_typ,
};
use crate::db::derived::parse_file::parse_file;
use crate::db::fixtures::load_vault_fixture;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::{
  File, FileHandle, FileMetadata, FuncSignature, LazyTyp, LitValue, Project, TdTypEnum,
};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::syntax::diagnostic::*;
use std::collections::HashMap;

#[test]
fn infer_anonymous_mapping_narrows_lit_fields() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "anonymous_mapping.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let result_typ = actual_node_typ(&db, root_node);
  let typ = result_typ.typ(&db).expect("should infer a type");
  let product = typ
    .as_td_product_typ()
    .expect("anonymous mapping should be Product");
  let fields = product.get_fields(&db);

  // String literal narrows to TdLiteralType(Str)
  let name_lazy = fields.get("name").expect("should have name field");
  let name_typ = name_lazy.resolve(&db).expect("should resolve");
  assert!(
    is_lit_string(&db, &name_typ, "Alice"),
    r#"name should be literal str "Alice""#
  );

  // Num literal narrows to TdLiteralType(Num)
  let age_lazy = fields.get("age").expect("should have age field");
  let age_typ = age_lazy.resolve(&db).expect("should resolve");
  assert!(
    is_lit_number(&db, &age_typ, "30"),
    r#"age should be literal num "30""#
  );

  // Bool literal narrows to TdLiteralType(Bool)
  let active_lazy = fields.get("active").expect("should have active field");
  let active_typ = active_lazy.resolve(&db).expect("should resolve");
  assert!(
    is_lit_bool(&db, &active_typ, true),
    "active should be literal bool true"
  );

  // Sequence ["a", 3] narrows to list[sum]
  let tags_lazy = fields.get("tags").expect("should have tags field");
  let tags_typ = tags_lazy.resolve(&db).expect("should resolve");
  let list = tags_typ
    .as_td_list_typ()
    .expect("tags should be a list type");
  let element = list.element(&db).expect("list should have element");
  let element_typ = element.resolve(&db).expect("element should resolve");
  let sum = element_typ
    .as_td_sum_typ()
    .expect("element should be a sum type");
  let members = sum.members(&db);
  assert_eq!(members.len(), 2, "tags should have 2 arms");
  let has_a = members.iter().any(|member| {
    member
      .resolve(&db)
      .is_some_and(|typ| is_lit_string(&db, &typ, "a"))
  });
  let has_3 = members.iter().any(|member| {
    member
      .resolve(&db)
      .is_some_and(|typ| is_lit_number(&db, &typ, "3"))
  });
  assert!(has_a, "arms should contain literal str 'a'");
  assert!(has_3, "arms should contain literal num '3'");
}

#[test]
fn actual_node_typ_of_schema_file_top_level_mapping_is_schema_typ() {
  let vault = vault_root();
  let schema_file_path = vault.join("_types/Person.td");

  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let file = File::new(
    &db,
    FileHandle::Path(schema_file_path.clone(), FileMetadata::default()),
  );
  let files = HashMap::from([(schema_file_path, file)]);
  let project = Project::new(&db, vault, files, None);

  let root_node = parse_file(&db, project, file).ast(&db);
  let result = actual_node_typ(&db, root_node);

  let typ = result.typ(&db);
  let expected_typ = Some(TdTypEnum::from(get_schema_meta_typ(&db)));
  assert!(
    typ == expected_typ,
    "top-level mapping of a schema file should have schema type"
  );
  assert!(
    result.diagnostics(&db).is_empty(),
    "expected no diagnostics, got: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn actual_node_typ_string_lit_returns_lit() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_person.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let entries = root_node.mapping_entries().expect("should have entries");
  let name_node = entries
    .into_iter()
    .find(|(key, _)| key == "name")
    .map(|(_, value)| value)
    .expect("should have name field");
  let result_typ = actual_node_typ(&db, name_node);
  let typ = result_typ.typ(&db).expect("should have a type");
  assert!(
    is_lit_string(&db, &typ, "Alice"),
    "string value should be literal str"
  );
}

#[test]
fn actual_node_typ_bool_returns_lit() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "anonymous_mapping.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let entries = root_node.mapping_entries().expect("should have entries");
  let active_node = entries
    .into_iter()
    .find(|(key, _)| key == "active")
    .map(|(_, value)| value)
    .expect("should have active field");
  let result_typ = actual_node_typ(&db, active_node);
  let typ = result_typ.typ(&db).expect("should have a type");
  assert!(
    is_lit_bool(&db, &typ, true),
    "bool value should be literal bool"
  );
}

#[test]
fn actual_node_typ_sequence_returns_list_typ() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "anonymous_mapping.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let entries = root_node.mapping_entries().expect("should have entries");
  let tags_node = entries
    .into_iter()
    .find(|(key, _)| key == "tags")
    .map(|(_, value)| value)
    .expect("should have tags field");
  let result_typ = actual_node_typ(&db, tags_node);
  let typ = result_typ.typ(&db).expect("should have a type");
  assert!(typ.is_td_list_typ(), "sequence should be a list type");
}

// Date strings narrow to date type, not Literal
#[test]
fn actual_node_typ_date_string_returns_simple_date() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_event.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let entries = root_node.mapping_entries().expect("should have entries");
  let date_node = entries
    .into_iter()
    .find(|(key, _)| key == "date")
    .map(|(_, value)| value)
    .expect("should have date field");
  let result_typ = actual_node_typ(&db, date_node);
  let typ = result_typ.typ(&db).expect("should have a type");
  assert_eq!(
    typ.display_name(&db),
    "date",
    "ISO date string should resolve to date"
  );
}

// Fref returns the resource's schema type, not typ_typ
#[test]
fn actual_node_typ_fref_returns_resource_typ() {
  let (db, project, file) = load_vault_fixture("typecheck/narrow_vault", "article_fref_status.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let entries = root_node.mapping_entries().expect("should have entries");
  // status: fref("summary.td").status
  let status_node = entries
    .into_iter()
    .find(|(key, _)| key == "status")
    .map(|(_, value)| value)
    .expect("should have status field");
  let result_typ = actual_node_typ(&db, status_node);
  if let Some(typ) = result_typ.typ(&db) {
    assert_ne!(
      typ.display_name(&db),
      "type",
      "fref field access should not return typ_typ"
    );
  }
}

// Num literal returns Literal(Num)
#[test]
fn actual_node_typ_number_returns_lit() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_person.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let entries = root_node.mapping_entries().expect("should have entries");
  let age_node = entries
    .into_iter()
    .find(|(key, _)| key == "age")
    .map(|(_, value)| value)
    .expect("should have age field");
  let result_typ = actual_node_typ(&db, age_node);
  let typ = result_typ.typ(&db).expect("should have a type");
  assert!(
    is_lit_number(&db, &typ, "30"),
    "number value should be literal num"
  );
}

#[test]
fn actual_node_typ_to_string_field_access_returns_func_typ() {
  let (db, _, _) = load_vault_fixture("typecheck/my_vault", "valid_person.td");
  let number_lit: TdTypEnum<'_> = get_lit_typ(&db, LitValue::Number("42".to_string())).into();

  let field_typ = number_lit
    .lookup_field_typ(&db, "to_string")
    .expect("should have to_string method");
  let expected_signature = FuncSignature::new(
    &db,
    None,
    vec![],
    LazyTyp::eager(get_string_typ(&db).into()),
  );
  let expected_func_typ: TdTypEnum = get_func_typ(&db, expected_signature).into();

  assert_eq!(field_typ, expected_func_typ);
}

// fref("./peer.td") in a file inside subdir/ resolves relative to that file, not vault root
#[test]
fn actual_node_typ_relative_fref_resolves_from_file_directory() {
  let (db, project, file) =
    load_vault_fixture("typecheck/narrow_vault", "subdir/with_relative_fref.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let entries = root_node.mapping_entries().expect("should have entries");
  let related_node = entries
    .into_iter()
    .find(|(key, _)| key == "related")
    .map(|(_, value)| value)
    .expect("should have 'related' field");
  let result = actual_node_typ(&db, related_node);
  let has_unresolved = result.diagnostics(&db).iter().any(|diagnostic| {
    matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnresolvedFileRef { .. },
        ..
      }
    )
  });
  assert!(
    !has_unresolved,
    r#"fref("./peer.td") should resolve relative to subdir/, not vault root: {:?}"#,
    result.diagnostics(&db)
  );
  assert!(
    result.typ(&db).is_some(),
    r#"fref("./peer.td") should have a resolved type"#
  );
}

#[test]
fn actual_node_typ_method_call_to_string_returns_string_typ() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "method_call.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let entries = root_node.mapping_entries().expect("should have entries");
  let result_node = entries
    .into_iter()
    .find(|(key, _)| key == "result")
    .map(|(_, value)| value)
    .expect("should have result field");
  let result = actual_node_typ(&db, result_node);
  let typ = result.typ(&db).expect("should have a type");
  let string_typ: TdTypEnum = get_string_typ(&db).into();
  assert_eq!(typ, string_typ);
}
