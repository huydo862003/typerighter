use super::helpers::{
  actual_node_typ, create_test_mapping, generalize_free_variables, get_result_typ,
};
use crate::db::derived::get_builtin_typs::{get_number_typ, get_obj_typ};
use crate::db::derived::parse_file::parse_file;
use crate::db::fixtures::load_vault_fixture;
use crate::db::types::{
  Binder, LazyTyp, TdBoundVariableTyp, TdFreeVariableTyp, TdFuncTyp, TdListTyp, TdProductTyp,
  TdStaticTyp, TdTypEnum, Variance,
};
use std::collections::BTreeMap;

// When a closure has no expected type context, param types are inferred from body usage
#[test]
fn actual_node_typ_closure_infers_param_typ_from_body() {
  let (db, project, file) =
    load_vault_fixture("typecheck/my_vault", "closure_infer_from_binary_op.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let entries = root_node.mapping_entries().expect("should have entries");
  let result_node = entries
    .into_iter()
    .find(|(key, _)| key == "result")
    .map(|(_, value)| value)
    .expect("should have result field");
  let result = actual_node_typ(&db, result_node);
  // The call should type-check: closure infers x: number from x + 1, returns number
  let typ = result.typ(&db).expect("should have a type");
  let number_typ: TdTypEnum = get_number_typ(&db).into();
  assert_eq!(
    typ.display_name(&db),
    number_typ.display_name(&db),
    "((x) -> x + 1)(5) should return number"
  );
  assert!(
    result.diagnostics(&db).is_empty(),
    "should have no diagnostics: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn actual_node_typ_generic_identity_closure_instantiates_to_arg_typ() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "closure_identity_generic.td");
  let root_node = parse_file(&db, project, file).ast(&db);
  let entries = root_node.mapping_entries().expect("should have entries");
  let result_node = entries
    .into_iter()
    .find(|(key, _)| key == "result")
    .map(|(_, value)| value)
    .expect("should have result field");
  let result = actual_node_typ(&db, result_node);
  // ((x) -> x)("hello") infers T = literal "hello", so return type is the literal type
  let typ = result.typ(&db).expect("should have a type");
  assert_eq!(
    typ.display_name(&db),
    r#""hello""#,
    "expected literal hello type"
  );
  assert!(
    result.diagnostics(&db).is_empty(),
    "should have no diagnostics: {:?}",
    result.diagnostics(&db)
  );
}

#[test]
fn nested_closure_bound_variable_scope_collision() {
  // ((x) -> (y) -> x)(42)("hello") should return number
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "nested_closure_identity.td");
  let result = get_result_typ(&db, project, file);
  let typ = result
    .typ(&db)
    .unwrap_or_else(|| panic!("should resolve. diagnostics: {:?}", result.diagnostics(&db)));
  // the outer closure captures x, so calling with 42 produces literal type 42
  assert_eq!(typ.display_name(&db), "42");
}

#[test]
fn check_generalize_product_with_free_variable() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let site = parse_file(&db, project, file).ast(&db);
  let (free_variables, bound_variables, mapping) = create_test_mapping(&db, site, 1);

  // { name: FreeVariable(0) } -> { name: BoundVariable(0) }
  let product: TdTypEnum = TdProductTyp::new(
    &db,
    None,
    BTreeMap::from([("name".to_string(), LazyTyp::eager(free_variables[0].into()))]),
  )
  .into();

  let result = generalize_free_variables(&db, &product, &mapping);
  if let TdTypEnum::TdProductTyp(result_product) = result {
    let name_typ = result_product
      .fields(&db)
      .get("name")
      .unwrap()
      .resolve(&db)
      .unwrap();
    assert_eq!(name_typ, bound_variables[0].into());
  } else {
    panic!("expected product type");
  }
}

#[test]
fn check_generalize_list_with_free_variable() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let site = parse_file(&db, project, file).ast(&db);
  let (free_variables, bound_variables, mapping) = create_test_mapping(&db, site, 1);

  // list[FreeVariable(0)] -> list[BoundVariable(0)]
  let list: TdTypEnum = TdListTyp::new(&db, Some(LazyTyp::eager(free_variables[0].into()))).into();

  let result = generalize_free_variables(&db, &list, &mapping);
  if let TdTypEnum::TdListTyp(result_list) = result {
    let element = result_list.get_typ_args(&db);
    assert_eq!(element[0], bound_variables[0].into());
  } else {
    panic!("expected list type");
  }
}

#[test]
fn check_generalize_function_with_free_variable() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let site = parse_file(&db, project, file).ast(&db);
  let (free_variables, bound_variables, mapping) = create_test_mapping(&db, site, 1);

  // (FreeVariable(0)) -> FreeVariable(0) should become (BoundVariable(0)) -> BoundVariable(0)
  let func: TdTypEnum = TdFuncTyp::get(
    &db,
    vec![free_variables[0].into()],
    free_variables[0].into(),
  )
  .into();

  let result = generalize_free_variables(&db, &func, &mapping);
  if let TdTypEnum::TdFuncTyp(result_func) = result {
    let signature = result_func.signature(&db);
    let param_typ = signature.params(&db)[0].resolve(&db).unwrap();
    let ret_typ = signature.ret(&db).resolve(&db).unwrap();
    assert_eq!(param_typ, bound_variables[0].into());
    assert_eq!(ret_typ, bound_variables[0].into());
  } else {
    panic!("expected function type");
  }
}

#[test]
fn check_generalize_skips_unmapped_free_variable() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let site = parse_file(&db, project, file).ast(&db);
  let (free_variables, bound_variables, mapping) = create_test_mapping(&db, site.clone(), 1);

  // A free variable from a different site, not in the mapping
  let other_site = {
    let other_file = project
      .files(&db)
      .iter()
      .find(|(path, _)| !path.ends_with("valid_person.td"))
      .map(|(_, file)| *file)
      .expect("fixture must have more than one file");
    parse_file(&db, project, other_file).ast(&db)
  };
  let other_bound = TdBoundVariableTyp::new(
    &db,
    Binder::Closure(other_site.clone()),
    0,
    LazyTyp::eager(get_obj_typ(&db).into()),
    Variance::Covariant,
  );
  let other_free = TdFreeVariableTyp::new(&db, other_bound, other_site);

  // { mapped: FreeVariable(0), unmapped: other_free }
  let product: TdTypEnum = TdProductTyp::new(
    &db,
    None,
    BTreeMap::from([
      (
        "mapped".to_string(),
        LazyTyp::eager(free_variables[0].into()),
      ),
      ("unmapped".to_string(), LazyTyp::eager(other_free.into())),
    ]),
  )
  .into();

  let result = generalize_free_variables(&db, &product, &mapping);
  if let TdTypEnum::TdProductTyp(result_product) = result {
    let fields = result_product.fields(&db);
    let mapped = fields.get("mapped").unwrap().resolve(&db).unwrap();
    let unmapped = fields.get("unmapped").unwrap().resolve(&db).unwrap();
    assert_eq!(mapped, bound_variables[0].into());
    // Unmapped free variable passes through unchanged
    assert_eq!(unmapped, other_free.into());
  } else {
    panic!("expected product type");
  }
}

#[test]
fn check_generalize_mixed_concrete_and_free() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let site = parse_file(&db, project, file).ast(&db);
  let (free_variables, bound_variables, mapping) = create_test_mapping(&db, site, 1);
  let number_typ: TdTypEnum = get_number_typ(&db).into();

  // { name: FreeVariable(0), age: number } -> { name: BoundVariable(0), age: number }
  let product: TdTypEnum = TdProductTyp::new(
    &db,
    None,
    BTreeMap::from([
      ("name".to_string(), LazyTyp::eager(free_variables[0].into())),
      ("age".to_string(), LazyTyp::eager(number_typ.clone())),
    ]),
  )
  .into();

  let result = generalize_free_variables(&db, &product, &mapping);
  if let TdTypEnum::TdProductTyp(result_product) = result {
    let fields = result_product.fields(&db);
    let name = fields.get("name").unwrap().resolve(&db).unwrap();
    let age = fields.get("age").unwrap().resolve(&db).unwrap();
    assert_eq!(name, bound_variables[0].into());
    assert_eq!(age, number_typ);
  } else {
    panic!("expected product type");
  }
}
