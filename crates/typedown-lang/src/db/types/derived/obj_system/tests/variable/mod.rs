use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use crate::db::derived::get_builtin_typs::{get_obj_typ, get_string_typ};
use crate::db::derived::parse_file::parse_file;
use crate::db::types::derived::obj_system::base::TdStaticTyp;
use crate::db::types::{
  Binder, BuiltinSchemaKind, LazyTyp, TdBoundVariableTyp, TdFreeVariableTyp, TdProductTyp,
  TdTypEnum, Variance,
};
use crate::tests::utils::fixture::load_local_vault;

/* field lookup delegation */

// free variable delegates field lookup to its upper bound type
#[test]
fn free_variable_should_delegate_field_lookup_to_upper_bound() {
  let (db, project, file) = load_local_vault(file!(), "my_vault", "valid_person.td");
  let site = parse_file(&db, project, file).get().value(&db).ast.clone();

  let string_typ: TdTypEnum = get_string_typ(&db).get().into();
  let mut fields = BTreeMap::new();
  fields.insert(IStr::new("name"), LazyTyp::eager(string_typ.clone()));
  let struct_typ: TdTypEnum = TdProductTyp::new(&db, None, fields).into();

  let bound = TdBoundVariableTyp::new(
    &db,
    Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
    0,
    LazyTyp::eager(struct_typ),
    Variance::Covariant,
  );
  let free_variable = TdFreeVariableTyp::new(&db, bound, site);

  assert_eq!(
    free_variable.lookup_field_typ(&db, "name"),
    Some(string_typ)
  );
  assert_eq!(
    free_variable.lookup_field_typ(&db, "nonexistent"),
    None
  );
}

/* instantiation site identity */

// same bound at different instantiation sites must produce distinct free variables
#[test]
fn free_variable_should_be_distinct_across_instantiation_sites() {
  let (db, project, _) = load_local_vault(file!(), "my_vault", "valid_person.td");
  let files: Vec<_> = project.value(&db).files.clone().values().copied().collect();
  let upper_bound = LazyTyp::eager(get_obj_typ(&db).get().into());

  let site_a = parse_file(&db, project, files[0])
    .get()
    .value(&db)
    .ast
    .clone();
  let site_b = parse_file(&db, project, files[1])
    .get()
    .value(&db)
    .ast
    .clone();

  let bound_a = TdBoundVariableTyp::new(
    &db,
    Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
    0,
    upper_bound.clone(),
    Variance::Covariant,
  );
  let variable_a = TdFreeVariableTyp::new(&db, bound_a, site_a);
  let bound_b = TdBoundVariableTyp::new(
    &db,
    Binder::BuiltinSchema(BuiltinSchemaKind::Obj),
    0,
    upper_bound,
    Variance::Covariant,
  );
  let variable_b = TdFreeVariableTyp::new(&db, bound_b, site_b);

  let typ_a: TdTypEnum = variable_a.into();
  let typ_b: TdTypEnum = variable_b.into();
  assert_ne!(typ_a, typ_b);
}
