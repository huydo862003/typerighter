use crate::db::derived::get_builtin_typs::{
  get_bool_typ, get_date_typ, get_datetime_typ, get_dict_typ, get_list_typ, get_never_typ,
  get_null_typ, get_number_typ, get_schema_meta_typ, get_string_typ, get_time_typ, get_typ_typ,
};
use crate::db::types::TdTypEnum;
use crate::tests::utils::fixture::make_db;
use crate::tests::utils::typ::format_typ;

/* builtin type display names */

// each builtin typ displays with its canonical lowercase name
#[test]
fn builtin_typs_should_display_canonical_names() {
  let db = make_db();
  let typs: Vec<TdTypEnum<'_>> = vec![
    get_string_typ(&db).get().into(),
    get_number_typ(&db).get().into(),
    get_bool_typ(&db).get().into(),
    get_date_typ(&db).get().into(),
    get_datetime_typ(&db).get().into(),
    get_time_typ(&db).get().into(),
    get_list_typ(&db).get().into(),
    get_dict_typ(&db).get().into(),
    get_typ_typ(&db).get().into(),
    get_schema_meta_typ(&db).get().into(),
    get_never_typ(&db).get().into(),
    get_null_typ(&db).get().into(),
  ];
  let output = typs
    .into_iter()
    .map(|typ| format_typ(&db, &typ))
    .collect::<Vec<_>>()
    .join("\n");
  assert_eq!(
    output,
    r#"string
number
boolean
date
datetime
time
list
dict
type
schema
never
null"#
  );
}
