use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use crate::db::derived::get_builtin_typs::{
  get_dict_typ, get_list_typ, get_number_typ, get_string_typ, get_sum_typ,
};
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::{LazyTyp, TdProductTyp, TdTypEnum};
use crate::tests::utils::fixture::make_db;
use crate::tests::utils::typ::format_typ;

/* composite type display names */

// a sum type displays members joined by ' | '
#[test]
fn sum_typ_should_display_members_pipe_separated() {
  let db = make_db();
  let sum_typ: TdTypEnum = get_sum_typ(
    &db,
    vec![
      LazyTyp::eager(get_string_typ(&db).get().into()),
      LazyTyp::eager(get_number_typ(&db).get().into()),
    ],
  )
  .get()
  .into();
  let output = format_typ(&db, &sum_typ);
  assert_eq!(output, r#"number | string"#);
}

// a product type displays as a brace-wrapped field list
#[test]
fn product_typ_should_display_as_brace_wrapped_fields() {
  let db = make_db();
  let product_typ: TdTypEnum = TdProductTyp::new(
    &db,
    None,
    BTreeMap::from([(
      IStr::new("name"),
      LazyTyp::eager(get_string_typ(&db).get().into()),
    )]),
  )
  .into();
  let output = format_typ(&db, &product_typ);
  assert_eq!(output, r#"{ name: string }"#);
}

// an instantiated list displays with the type argument in brackets
#[test]
fn instantiated_list_typ_should_display_with_type_arg() {
  let db = make_db();
  let list_string_typ = TdTypEnum::from(get_list_typ(&db).get())
    .instantiate(&db, vec![LazyTyp::eager(get_string_typ(&db).get().into())]);
  let output = format_typ(&db, &list_string_typ.value(&db).typ);
  assert_eq!(output, r#"list[string]"#);
}

// an instantiated dict displays both key and value type args in brackets
#[test]
fn instantiated_dict_typ_should_display_with_key_and_value_args() {
  let db = make_db();
  let dict_string_number = TdTypEnum::from(get_dict_typ(&db).get()).instantiate(
    &db,
    vec![
      LazyTyp::eager(get_string_typ(&db).get().into()),
      LazyTyp::eager(get_number_typ(&db).get().into()),
    ],
  );
  let output = format_typ(&db, &dict_string_number.value(&db).typ);
  assert_eq!(output, r#"dict[string, number]"#);
}

// an anonymous product with no name displays as a brace-wrapped field list
#[test]
fn anonymous_product_typ_should_display_as_brace_wrapped_fields() {
  let db = make_db();
  let product_typ: TdTypEnum = TdProductTyp::new(
    &db,
    None,
    BTreeMap::from([(
      IStr::new("name"),
      LazyTyp::eager(get_string_typ(&db).get().into()),
    )]),
  )
  .into();
  let output = format_typ(&db, &product_typ);
  assert_eq!(output, r#"{ name: string }"#);
}
