use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use super::super::utils::{create_test_mapping, format_typ, generalize_free_variables};
use crate::db::derived::get_builtin_typs::{get_number_typ, get_obj_typ};
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{
  Binder, LazyTyp, TdBoundVariableTyp, TdFreeVariableTyp, TdFuncTyp, TdListTyp, TdProductTyp,
  TdTypEnum, Variance,
};
use crate::tests::utils::fixture::load_local_vault;

/* generalize_free_variables - product types */

// Product type with one free variable field should have that field replaced by its bound variable
#[test]
fn generalize_product_should_replace_free_variable_with_bound() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
  let site = parse_file(&db, project, file).get().value(&db).ast.clone();
  let (free_variables, _bound_variables, mapping) = create_test_mapping(&db, site, 1);

  let product: TdTypEnum = TdProductTyp::new(
    &db,
    None,
    BTreeMap::from([(IStr::new("name"), LazyTyp::eager(free_variables[0].into()))]),
  )
  .into();

  let result = generalize_free_variables(&db, &product, &mapping);
  let output = format_typ(&db, &result);
  assert_eq!(output, r#"{ name: bound(T0) }"#);
}

/* generalize_free_variables - list types */

// List type with a free variable element should have that element replaced by its bound variable
#[test]
fn generalize_list_should_replace_free_variable_with_bound() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
  let site = parse_file(&db, project, file).get().value(&db).ast.clone();
  let (free_variables, _bound_variables, mapping) = create_test_mapping(&db, site, 1);

  let list: TdTypEnum = TdListTyp::new(&db, Some(LazyTyp::eager(free_variables[0].into()))).into();

  let result = generalize_free_variables(&db, &list, &mapping);
  let output = format_typ(&db, &result);
  assert_eq!(output, r#"list[bound(T0)]"#);
}

/* generalize_free_variables - function types */

// Function type with free variable in param and return position replaces both
#[test]
fn generalize_function_should_replace_free_variables_in_params_and_return() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
  let site = parse_file(&db, project, file).get().value(&db).ast.clone();
  let (free_variables, _bound_variables, mapping) = create_test_mapping(&db, site, 1);

  let func: TdTypEnum = TdFuncTyp::get(
    &db,
    vec![free_variables[0].into()],
    free_variables[0].into(),
  )
  .into();

  let result = generalize_free_variables(&db, &func, &mapping);
  let output = format_typ(&db, &result);
  assert_eq!(output, r#"fn(bound(T0)) -> bound(T0)"#);
}

/* generalize_free_variables - unmapped free variables */

// Free variable from a different site not in the mapping should pass through unchanged
#[test]
fn generalize_should_skip_unmapped_free_variable() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
  let site = parse_file(&db, project, file).get().value(&db).ast.clone();
  let (free_variables, _bound_variables, mapping) = create_test_mapping(&db, site, 1);

  let other_site = {
    let other_file = project
      .value(&db)
      .files
      .iter()
      .find(|(path, _)| !path.ends_with("valid_person.td"))
      .map(|(_, file)| *file)
      .expect("fixture must have more than one file");
    parse_file(&db, project, other_file)
      .get()
      .value(&db)
      .ast
      .clone()
  };
  let other_bound = TdBoundVariableTyp::new(
    &db,
    Binder::Closure(other_site.clone()),
    0,
    LazyTyp::eager(get_obj_typ(&db).get().into()),
    Variance::Covariant,
  );
  let other_free = TdFreeVariableTyp::new(&db, other_bound, other_site);

  let product: TdTypEnum = TdProductTyp::new(
    &db,
    None,
    BTreeMap::from([
      (
        IStr::new("mapped"),
        LazyTyp::eager(free_variables[0].into()),
      ),
      (IStr::new("unmapped"), LazyTyp::eager(other_free.into())),
    ]),
  )
  .into();

  let result = generalize_free_variables(&db, &product, &mapping);
  let output = format_typ(&db, &result);
  assert_eq!(output, r#"{ mapped: bound(T0), unmapped: free(T0) }"#);
}

// Product with both free variable and concrete fields should replace only the free variable
#[test]
fn generalize_mixed_product_should_replace_only_free_variables() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
  let site = parse_file(&db, project, file).get().value(&db).ast.clone();
  let (free_variables, _bound_variables, mapping) = create_test_mapping(&db, site, 1);
  let number_typ: TdTypEnum = get_number_typ(&db).get().into();

  let product: TdTypEnum = TdProductTyp::new(
    &db,
    None,
    BTreeMap::from([
      (IStr::new("name"), LazyTyp::eager(free_variables[0].into())),
      (IStr::new("age"), LazyTyp::eager(number_typ)),
    ]),
  )
  .into();

  let result = generalize_free_variables(&db, &product, &mapping);
  let output = format_typ(&db, &result);
  assert_eq!(output, r#"{ age: number, name: bound(T0) }"#);
}
