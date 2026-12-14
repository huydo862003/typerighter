use crate::db::derived::get_builtin_typs::get_lit_typ;
use crate::db::types::{LitValue, TdTypEnum};
use crate::tests::utils::fixture::make_db;
use crate::tests::utils::typ::format_typ;

/* literal type display names */

// string literal displays with surrounding double quotes
#[test]
fn string_literal_typ_should_display_with_quotes() {
  let db = make_db();
  let lit_typ: TdTypEnum = get_lit_typ(&db, LitValue::String("draft".to_string()))
    .get()
    .into();
  let output = format_typ(&db, &lit_typ);
  assert_eq!(output, r#""draft""#);
}

// number literal displays as the raw numeric string
#[test]
fn number_literal_typ_should_display_as_raw_number() {
  let db = make_db();
  let lit_typ: TdTypEnum = get_lit_typ(&db, LitValue::Number("42".to_string()))
    .get()
    .into();
  let output = format_typ(&db, &lit_typ);
  assert_eq!(output, r#"42"#);
}

// bool literal displays as an unquoted keyword
#[test]
fn bool_literal_typ_should_display_as_unquoted_keyword() {
  let db = make_db();
  let lit_typ: TdTypEnum = get_lit_typ(&db, LitValue::Bool(true)).get().into();
  let output = format_typ(&db, &lit_typ);
  assert_eq!(output, r#"true"#);
}
