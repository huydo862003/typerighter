use super::helpers::{get_field_node, make_db, make_project, make_root_node};
use crate::db::types::{
  LazyTyp, LitValue, TdBoolObj, TdNumberObj, TdObjEnum, TdRuntimeObj, TdStaticTyp, TdStringObj,
  TdTypEnum, TdTypTyp,
};
use crate::db::{
  derived::evaluate::evaluate_resource::evaluate_resource,
  derived::evaluate::evaluate_typ::evaluate_typ,
  derived::evaluate::utils::construct_from_node,
  derived::get_builtin_typs::{get_bool_typ, get_list_typ, get_number_typ, get_string_typ},
  derived::name_resolver::file_symbol::file_symbol,
  derived::name_resolver::scope::get_file_runtime_scope,
  derived::parse_file::parse_file,
  derived::typechecker::actual_node_typ::actual_node_typ,
  fixtures::load_vault_fixture,
};

#[test]
fn construct_str() {
  let db = make_db();
  let obj = get_string_typ(&db)
    .construct(
      &db,
      make_project(&db),
      vec![TdStringObj::new(&db, "hello".to_string()).into()],
    )
    .unwrap();
  assert_eq!(obj.as_td_string_obj().unwrap().value(&db), "hello");
}

#[test]
fn construct_num() {
  let db = make_db();
  let obj = get_number_typ(&db)
    .construct(
      &db,
      make_project(&db),
      vec![TdNumberObj::new(&db, 42.0).into()],
    )
    .unwrap();
  assert_eq!(obj.as_td_number_obj().unwrap().value(&db), 42.0);
}

#[test]
fn construct_bool() {
  let db = make_db();
  let obj = get_bool_typ(&db)
    .construct(
      &db,
      make_project(&db),
      vec![TdBoolObj::new(&db, true).into()],
    )
    .unwrap();
  assert!(obj.as_td_bool_obj().unwrap().value(&db));
}

#[test]
fn construct_string_returns_none_for_wrong_typ() {
  let db = make_db();
  assert!(
    get_string_typ(&db)
      .construct(
        &db,
        make_project(&db),
        vec![TdNumberObj::new(&db, 42.0).into()]
      )
      .is_none()
  );
}

// Product type construct from a mapping
#[test]
fn construct_product() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let root = parse_file(&db, project, file).ast(&db);
  let scope = get_file_runtime_scope(&db, project, file);
  let obj = construct_from_node(&db, root, scope, &mut vec![]).unwrap();
  let name_obj = obj.get_owned_field(&db, "name").unwrap();
  let name = name_obj.as_td_string_obj().unwrap();
  assert_eq!(name.value(&db), "Alice");
}

// List construct from a sequence
#[test]
fn construct_list() {
  let db = make_db();
  let list_num = TdTypEnum::from(get_list_typ(&db))
    .instantiate(&db, vec![LazyTyp::eager(get_number_typ(&db).into())]);
  let items: Vec<TdObjEnum<'_>> = vec![
    TdNumberObj::new(&db, 1.0).into(),
    TdNumberObj::new(&db, 2.0).into(),
  ];
  assert!(
    list_num
      .typ(&db)
      .construct(&db, make_project(&db), items)
      .is_some()
  );
}

// Schema construct via evaluate_typ
#[test]
fn construct_schema() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Person.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let typ = evaluate_typ(&db, symbol).typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  assert!(schema.fields(&db).contains_key("name"));
}

#[test]
fn construct_object_typ_fallback_to_dict() {
  let db = make_db();
  let root = make_root_node(
    &db,
    r#"---
name: "Alice"
age: 42
---"#,
  );
  let name_node = get_field_node(&db, &root, "name");
  let scope = get_file_runtime_scope(&db, name_node.project, name_node.file);
  let obj = construct_from_node(&db, name_node, scope, &mut vec![]).unwrap();
  assert_eq!(obj.as_td_string_obj().unwrap().value(&db), "Alice");
}

#[test]
fn construct_typ_typ() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Person.td");
  let root = parse_file(&db, project, file).ast(&db);
  let scope = get_file_runtime_scope(&db, project, file);
  let obj = construct_from_node(&db, root, scope, &mut vec![]).unwrap();
  assert!(
    obj
      .as_td_typ_obj()
      .and_then(|typ| typ.as_td_schema_typ())
      .unwrap()
      .fields(&db)
      .contains_key("name")
  );
}

#[test]
fn construct_typ_typ_rejects_non_schema() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let root = parse_file(&db, project, file).ast(&db);
  let scope = get_file_runtime_scope(&db, project, file);
  assert!(
    TdTypTyp::get(&db)
      .construct(&db, make_project(&db), vec![])
      .is_none()
  );
  let _ = construct_from_node(&db, root, scope, &mut vec![]);
}

#[test]
fn evaluate_typ_fref_resolves_referenced_typ() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "with_fref.td");
  let root = parse_file(&db, project, file).ast(&db);
  let root = root;
  let entries = root.mapping_entries().unwrap();
  let friend_node = entries
    .into_iter()
    .find(|(key, _)| key == "friend")
    .map(|(_, value)| value)
    .expect("should have friend field");
  let typ_result = actual_node_typ(&db, friend_node);
  let typ = typ_result.typ(&db).expect("fref should return a type");
  assert_eq!(typ.display_name(&db), "Person");
}

#[test]
fn evaluate_typ_asset_returns_blob_typ() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "icon.svg");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  assert!(symbol.kind(&db).is_asset());
  let result = evaluate_typ(&db, symbol);
  assert!(result.diagnostics(&db).is_empty());
  assert!(result.typ(&db).unwrap().is_td_blob_typ());
  let obj = evaluate_resource(&db, symbol).value(&db).unwrap();
  let format_obj = obj.get_owned_field(&db, "format").unwrap();
  let format = format_obj.as_td_string_obj().unwrap();
  assert_eq!(format.value(&db), "svg");
}

// Enum schema where type is a union of string literals
#[test]
fn evaluate_enum_schema() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Status.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  let typ = result.typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  let status_field = schema.fields(&db).get("status").unwrap().clone();
  let typ = status_field.field_typ.resolve(&db).unwrap();
  let sum = typ.as_td_sum_typ().expect("status should be a sum type");
  assert_eq!(sum.members(&db).len(), 3, "status should have 3 members");
}

// Mixed union where type is a union of literal and simple types
#[test]
fn evaluate_mixed_union_schema() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/Mixed.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  let typ = result.typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  let value_field = schema.fields(&db).get("value").unwrap().clone();
  let typ = value_field.field_typ.resolve(&db).unwrap();
  let sum = typ.as_td_sum_typ().expect("value should be a sum type");
  assert_eq!(sum.members(&db).len(), 3, "should have 3 members");
  let has_draft = sum.members(&db).iter().any(|member| {
    member.resolve(&db).is_some_and(|typ| {
      typ
        .as_td_lit_typ()
        .is_some_and(|lit| lit.value(&db) == LitValue::String("draft".to_string()))
    })
  });
  assert!(has_draft, "sum members should contain 'draft'");
}

#[test]
fn evaluate_pipe_enum_schema() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "_types/WithPipeEnum.td");
  let symbol = file_symbol(&db, project, file).value(&db).unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.diagnostics(&db).is_empty(),
    "pipe enum: {:?}",
    result.diagnostics(&db)
  );
  let typ = result.typ(&db).unwrap();
  let schema = typ.as_td_schema_typ().unwrap();
  let fields = schema.fields(&db);

  // ('draft' | 'published' | 'archived') -> sum of 3
  let parens = fields
    .get("parens")
    .unwrap()
    .field_typ
    .resolve(&db)
    .unwrap();
  assert_eq!(parens.as_td_sum_typ().unwrap().members(&db).len(), 3);

  // 'low' | 'medium' | 'high' -> sum of 3
  let bare = fields.get("bare").unwrap().field_typ.resolve(&db).unwrap();
  assert_eq!(bare.as_td_sum_typ().unwrap().members(&db).len(), 3);

  // ('draft' | 'published' | 'archived')? -> flattened to sum('draft', 'published', 'archived', null)
  let parens_option = fields
    .get("parens_optional")
    .unwrap()
    .field_typ
    .resolve(&db)
    .unwrap();
  let parens_option_sum = parens_option.as_td_sum_typ().unwrap();
  assert_eq!(parens_option_sum.members(&db).len(), 4);

  // 'low' | 'medium' | 'high'? -> 'low' | 'medium' | ('high' | null) -> flattened to 4
  let bare_option = fields
    .get("bare_optional")
    .unwrap()
    .field_typ
    .resolve(&db)
    .unwrap();
  let bare_option_sum = bare_option.as_td_sum_typ().unwrap();
  assert_eq!(bare_option_sum.members(&db).len(), 4);

  // list['frontend' | 'backend' | 'devops'] -> list type
  let pipe_list = fields
    .get("pipe_list")
    .unwrap()
    .field_typ
    .resolve(&db)
    .unwrap();
  assert!(
    pipe_list.is_td_list_typ(),
    "pipe_list: {}",
    pipe_list.display_name(&db)
  );

  // list['frontend' | 'backend' | 'devops']? -> sum(list, null)
  let pipe_list_option = fields
    .get("pipe_list_optional")
    .unwrap()
    .field_typ
    .resolve(&db)
    .unwrap();
  let pipe_list_option_sum = pipe_list_option.as_td_sum_typ().unwrap();
  assert_eq!(pipe_list_option_sum.members(&db).len(), 2);
}
