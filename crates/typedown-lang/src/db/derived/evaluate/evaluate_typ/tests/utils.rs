//! evaluate_typ domain helpers for tests

use std::collections::{BTreeMap, HashSet};
use std::thread::Builder;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::evaluate::evaluate_typ::{evaluate_typ, resolve_property_descriptor};
use crate::db::derived::evaluate::utils::construct_from_node;
use crate::db::derived::get_builtin_typs::{
  get_bool_typ, get_date_typ, get_datetime_typ, get_dict_typ, get_list_typ, get_lit_typ,
  get_never_typ, get_null_typ, get_number_typ, get_schema_meta_typ, get_string_typ, get_sum_typ,
  get_time_typ, get_typ_typ,
};
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::typecheck::{is_subtyp_of, validate_typ_params};
use crate::db::types::{
  Binder, BuiltinSchemaKind, LazyTyp, LitValue, Symbol, SymbolKind, TdBlobTyp, TdBoolObj,
  TdBoundVariableTyp, TdNumberObj, TdObjEnum, TdProductTyp, TdStringObj, TdTypEnum, TypParams,
  Variance,
};
use crate::tests::utils::diagnostic::render_diagnostics_section;
use crate::tests::utils::fixture::{
  get_field_node, load_vault_fixture, make_db, make_project, make_root_node,
};
use crate::tests::utils::obj::render_obj;
use crate::tests::utils::typ::{render_typ, render_typ_result};

// Resolve and render a property descriptor from inline YAML content
pub(super) fn render_property_descriptor(content: &str, property_name: &str) -> String {
  let mut db = make_db();
  let root = make_root_node(&mut db, content);
  let mut diagnostics = vec![];
  let entries = root.mapping_entries().expect("should have entries");
  let (_, props_node) = entries.iter().find(|(key, _)| key == "properties").unwrap();
  let props_entries = props_node.mapping_entries().expect("should have entries");
  let (_, prop_node) = props_entries
    .iter()
    .find(|(key, _)| key == property_name)
    .unwrap();
  let descriptor = resolve_property_descriptor(&db, prop_node.clone(), &mut diagnostics);
  let descriptor_str = match descriptor {
    Some(desc) => {
      let typ_name = desc
        .field_typ
        .resolve(&db)
        .map(|typ| typ.display_name(&db))
        .unwrap_or_else(|| "<unresolved>".to_string());
      let default_str = match desc.default_value {
        Some(obj) => format!(
          "Some({})",
          render_obj(&db, &obj, &mut HashSet::new(), false)
        ),
        None => "None".to_string(),
      };
      format!(
        "Some(type={typ_name}, default={default_str}, computed={})",
        desc.computed_func.is_some()
      )
    }
    None => "None".to_string(),
  };
  format!(
    "descriptor: {descriptor_str}\n{}",
    render_diagnostics_section(&diagnostics)
  )
}

// Construct an object from a named field in inline YAML content, render result
// Uses an extended stack to handle deeply recursive closures
pub(super) fn render_construct_from_node(content: &str, field_name: &str) -> String {
  let owned_content = content.to_string();
  let owned_field = field_name.to_string();
  Builder::new()
    .stack_size(4 * 1024 * 1024)
    .spawn(move || render_construct_from_node_inner(&owned_content, &owned_field))
    .unwrap()
    .join()
    .unwrap()
}

fn render_construct_from_node_inner(content: &str, field_name: &str) -> String {
  let mut db = make_db();
  let root = make_root_node(&mut db, content);
  let field = get_field_node(&root, field_name);
  let scope = get_file_runtime_scope(&db, field.project, field.file);
  let mut diagnostics = vec![];
  let value_str = match construct_from_node(&db, field, scope, &mut diagnostics) {
    Some(obj) => render_obj(&db, &obj, &mut HashSet::new(), false),
    None => "none".to_string(),
  };
  format!(
    "value: {value_str}\n{}",
    render_diagnostics_section(&diagnostics)
  )
}

// Evaluate type and resource for an asset file, render combined summary
pub(super) fn render_asset_typ_and_resource(vault: &str, file: &str) -> String {
  let (db, project, target_file) = load_vault_fixture(vault, file);
  let symbol = file_symbol(&db, project, target_file)
    .value(&db)
    .value
    .unwrap();
  let is_asset = symbol.value(&db).kind.clone().is_asset();
  let typ_result = evaluate_typ(&db, symbol);
  let is_blob_typ =
    typ_result.value(&db).typ.clone().is_some_and(|typ| {
      matches!(typ, TdTypEnum::TdBlobTyp(_)) || typ == TdBlobTyp::get(&db).into()
    });
  let resource_result = evaluate_resource(&db, symbol);
  let resource_str = match resource_result.value(&db).value.clone() {
    Some(obj) => render_obj(&db, &obj, &mut HashSet::new(), false),
    None => "none".to_string(),
  };
  format!(
    "is_asset: {is_asset}\nis_blob_typ: {is_blob_typ}\n{}\nresource: {resource_str}\n{}",
    render_typ_result(&db, &typ_result),
    render_diagnostics_section(&resource_result.value(&db).diagnostics.clone())
  )
}

// Evaluate the subtype relationship between two schema files in both directions
pub(super) fn render_subtype_relation(vault: &str, child_file: &str, parent_file: &str) -> String {
  let (db, project, child) = load_vault_fixture(vault, child_file);
  let parent_suffix = parent_file.rsplit('/').next().unwrap_or(parent_file);
  let parent = project
    .value(&db)
    .files
    .clone()
    .iter()
    .find(|(path, _)| path.ends_with(parent_suffix))
    .map(|(_, file)| *file)
    .unwrap_or_else(|| panic!("parent file '{parent_file}' not found in vault"));
  let child_symbol = file_symbol(&db, project, child).value(&db).value.unwrap();
  let parent_symbol = file_symbol(&db, project, parent).value(&db).value.unwrap();
  let child_typ = evaluate_typ(&db, child_symbol)
    .value(&db)
    .typ
    .clone()
    .unwrap();
  let parent_typ = evaluate_typ(&db, parent_symbol)
    .value(&db)
    .typ
    .clone()
    .unwrap();
  let child_name = child_typ.display_name(&db);
  let parent_name = parent_typ.display_name(&db);
  let child_sub_parent = is_subtyp_of(&db, &child_typ, &parent_typ);
  let parent_sub_child = is_subtyp_of(&db, &parent_typ, &child_typ);
  format!(
    "{child_name} <: {parent_name} = {child_sub_parent}\n{parent_name} <: {child_name} = {parent_sub_child}"
  )
}

// Evaluate two schemas and render both results with file labels
pub(super) fn render_circular_schemas(vault: &str, file_a: &str, file_b: &str) -> String {
  let (db, project, target_a) = load_vault_fixture(vault, file_a);
  let suffix_b = file_b.rsplit('/').next().unwrap_or(file_b);
  let target_b = project
    .value(&db)
    .files
    .clone()
    .iter()
    .find(|(path, _)| path.ends_with(suffix_b))
    .map(|(_, file)| *file)
    .unwrap_or_else(|| panic!("file '{file_b}' not found in vault"));
  let result_a = evaluate_typ(
    &db,
    file_symbol(&db, project, target_a)
      .value(&db)
      .value
      .unwrap(),
  );
  let result_b = evaluate_typ(
    &db,
    file_symbol(&db, project, target_b)
      .value(&db)
      .value
      .unwrap(),
  );
  format!(
    "== {file_a} ==\n{}\n== {file_b} ==\n{}",
    render_typ_result(&db, &result_a),
    render_typ_result(&db, &result_b)
  )
}

// Evaluate a builtin schema kind and render result
pub(super) fn render_builtin_schema_typ(kind: BuiltinSchemaKind) -> String {
  let db = make_db();
  let symbol = Symbol::new(&db, SymbolKind::BuiltinSchema(kind));
  let result = evaluate_typ(&db, symbol);
  render_typ_result(&db, &result)
}

// Construct a string value and render result
pub(super) fn render_string_construct(input: &str) -> String {
  let mut db = make_db();
  let project = make_project(&mut db);
  let obj = get_string_typ(&db).construct(
    &db,
    project,
    vec![TdStringObj::new(&db, input.to_string()).into()],
  );
  render_optional_obj(&db, obj)
}

// Construct a number value and render result
pub(super) fn render_number_construct(input: f64) -> String {
  let mut db = make_db();
  let project = make_project(&mut db);
  let obj = get_number_typ(&db).construct(&db, project, vec![TdNumberObj::new(&db, input).into()]);
  render_optional_obj(&db, obj)
}

// Construct a bool value and render result
pub(super) fn render_bool_construct(input: bool) -> String {
  let mut db = make_db();
  let project = make_project(&mut db);
  let obj = get_bool_typ(&db).construct(&db, project, vec![TdBoolObj::new(&db, input).into()]);
  render_optional_obj(&db, obj)
}

// Attempt to construct a string from a number value (mismatch case)
pub(super) fn render_string_construct_with_number(input: f64) -> String {
  let mut db = make_db();
  let project = make_project(&mut db);
  let obj = get_string_typ(&db).construct(&db, project, vec![TdNumberObj::new(&db, input).into()]);
  render_optional_obj(&db, obj)
}

// Construct a list of numbers and render result
pub(super) fn render_list_number_construct(values: &[f64]) -> String {
  let mut db = make_db();
  let project = make_project(&mut db);
  let list_num = TdTypEnum::from(get_list_typ(&db))
    .instantiate(&db, vec![LazyTyp::eager(get_number_typ(&db).into())]);
  let items = values
    .iter()
    .map(|value| TdNumberObj::new(&db, *value).into())
    .collect();
  let obj = list_num
    .value(&db)
    .typ
    .clone()
    .construct(&db, project, items);
  render_optional_obj(&db, obj)
}

// Render display names for all builtin primitive types
pub(super) fn render_builtin_display_names() -> String {
  let db = make_db();
  let typs: Vec<TdTypEnum<'_>> = vec![
    get_string_typ(&db).into(),
    get_number_typ(&db).into(),
    get_bool_typ(&db).into(),
    get_date_typ(&db).into(),
    get_datetime_typ(&db).into(),
    get_time_typ(&db).into(),
    get_list_typ(&db).into(),
    get_dict_typ(&db).into(),
    get_typ_typ(&db).into(),
    get_schema_meta_typ(&db).into(),
    get_never_typ(&db).into(),
    get_null_typ(&db).into(),
  ];
  typs
    .into_iter()
    .map(|typ| render_typ(&db, &typ))
    .collect::<Vec<_>>()
    .join("\n")
}

// Render display name of a sum type (string | number)
pub(super) fn render_sum_display_name() -> String {
  let db = make_db();
  let sum_typ: TdTypEnum = get_sum_typ(
    &db,
    vec![
      LazyTyp::eager(get_string_typ(&db).into()),
      LazyTyp::eager(get_number_typ(&db).into()),
    ],
  )
  .into();
  render_typ(&db, &sum_typ)
}

// Render display name of a product type with a single string field
pub(super) fn render_product_display_name(name: Option<&str>) -> String {
  let db = make_db();
  let product_typ: TdTypEnum = TdProductTyp::new(
    &db,
    name.map(str::to_string),
    BTreeMap::from([(
      "name".to_string(),
      LazyTyp::eager(get_string_typ(&db).into()),
    )]),
  )
  .into();
  render_typ(&db, &product_typ)
}

// Render display name of an instantiated list[string] type
pub(super) fn render_instantiated_list_display_name() -> String {
  let db = make_db();
  let list_string_typ = TdTypEnum::from(get_list_typ(&db))
    .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).into())]);
  render_typ(&db, &list_string_typ.value(&db).typ.clone())
}

// Render display name of an instantiated dict[string, number] type
pub(super) fn render_instantiated_dict_display_name() -> String {
  let db = make_db();
  let dict_string_number = TdTypEnum::from(get_dict_typ(&db)).instantiate(
    &db,
    vec![
      LazyTyp::eager(get_string_typ(&db).into()),
      LazyTyp::eager(get_number_typ(&db).into()),
    ],
  );
  render_typ(&db, &dict_string_number.value(&db).typ.clone())
}

// Render display name of a literal type
pub(super) fn render_literal_display_name(value: LitValue) -> String {
  let db = make_db();
  let lit_typ: TdTypEnum = get_lit_typ(&db, value).into();
  render_typ(&db, &lit_typ)
}

// Validate a type parameter that violates the bound, render diagnostic
pub(super) fn render_validate_typ_params_violation() -> String {
  let db = make_db();
  let number_typ = TdTypEnum::from(get_number_typ(&db));
  let string_typ = TdTypEnum::from(get_string_typ(&db));
  let params = TypParams::new(
    &db,
    vec![TdBoundVariableTyp::new(
      &db,
      Binder::BuiltinSchema(BuiltinSchemaKind::String),
      0,
      LazyTyp::eager(number_typ),
      Variance::Covariant,
    )],
    vec![],
  );
  let diagnostics = validate_typ_params(&db, Some(&params), &[LazyTyp::eager(string_typ)]);
  render_diagnostics_section(&diagnostics)
}

fn render_optional_obj(db: &TypedownDatabase, obj: Option<TdObjEnum<'_>>) -> String {
  match obj {
    Some(value) => format!(
      "Some({})",
      render_obj(db, &value, &mut HashSet::new(), false)
    ),
    None => "None".to_string(),
  }
}
