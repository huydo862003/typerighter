use std::collections::BTreeMap;

use crate::db::derived::get_builtin_typs::{
  get_bool_typ, get_dict_typ, get_list_typ, get_lit_typ, get_never_typ, get_null_typ,
  get_number_typ, get_string_typ, get_sum_typ, get_typ_typ,
};
use crate::db::types::{LazyTyp, LitValue, TdProductTyp, TdStaticTyp, TdTypEnum};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::tests::utils::typ::format_typ;

/* runtime_typ */

// constructible static types resolve to their runtime counterparts while abstract types return None
#[test]
fn runtime_typ_should_resolve_constructible_types_and_reject_abstract_types() {
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let string_typ: TdTypEnum = get_string_typ(&db).get().into();
  let number_typ: TdTypEnum = get_number_typ(&db).get().into();
  let bool_typ: TdTypEnum = get_bool_typ(&db).get().into();
  let list_typ: TdTypEnum = get_list_typ(&db).get().into();
  let dict_typ: TdTypEnum = get_dict_typ(&db).get().into();
  let null_typ: TdTypEnum = get_null_typ(&db).get().into();
  let typ_typ_value: TdTypEnum = get_typ_typ(&db).get().into();
  let never_typ: TdTypEnum = get_never_typ(&db).get().into();
  let product_typ: TdTypEnum = TdProductTyp::new(&db, None, BTreeMap::new()).into();
  let sum_typ: TdTypEnum = get_sum_typ(
    &db,
    vec![
      LazyTyp::eager(string_typ.clone()),
      LazyTyp::eager(number_typ.clone()),
    ],
  )
  .get()
  .into();
  let list_string: TdTypEnum = get_list_typ(&db)
    .get()
    .instantiate(&db, vec![LazyTyp::eager(string_typ.clone())])
    .value(&db)
    .typ
    .clone();
  let dict_string_number: TdTypEnum = get_dict_typ(&db)
    .get()
    .instantiate(
      &db,
      vec![
        LazyTyp::eager(string_typ.clone()),
        LazyTyp::eager(number_typ.clone()),
      ],
    )
    .value(&db)
    .typ
    .clone();

  let cases: Vec<(&str, TdTypEnum<'_>)> = vec![
    (
      "lit_string",
      get_lit_typ(&db, LitValue::String("hello".into()))
        .get()
        .into(),
    ),
    (
      "lit_number",
      get_lit_typ(&db, LitValue::Number("42".into())).get().into(),
    ),
    (
      "lit_bool",
      get_lit_typ(&db, LitValue::Bool(true)).get().into(),
    ),
    ("string", string_typ),
    ("number", number_typ),
    ("boolean", bool_typ),
    ("list", list_typ),
    ("dict", dict_typ),
    ("null", null_typ),
    ("list[string]", list_string),
    ("dict[string, number]", dict_string_number),
    ("type", typ_typ_value),
    ("sum", sum_typ),
    ("never", never_typ),
    ("product", product_typ),
  ];

  let output: String = cases
    .into_iter()
    .map(|(label, typ)| {
      let resolved = match typ.runtime_typ(&db) {
        Some(runtime) => format!("Some({})", format_typ(&db, &runtime)),
        None => "None".to_string(),
      };
      format!("{label} -> {resolved}")
    })
    .collect::<Vec<_>>()
    .join("\n");

  assert_eq!(
    output,
    r#"lit_string -> Some(string)
lit_number -> Some(number)
lit_bool -> Some(boolean)
string -> Some(string)
number -> Some(number)
boolean -> Some(boolean)
list -> None
dict -> None
null -> Some(null)
list[string] -> Some(list[string])
dict[string, number] -> Some(dict[string, number])
type -> Some(type)
sum -> None
never -> None
product -> None"#
  );
}
