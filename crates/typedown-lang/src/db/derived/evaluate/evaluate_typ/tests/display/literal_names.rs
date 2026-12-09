use super::super::utils::render_literal_display_name;
use crate::db::types::LitValue;

/* literal type display names */

// string literal displays with surrounding double quotes
#[test]
fn string_literal_typ_should_display_with_quotes() {
  let output = render_literal_display_name(LitValue::String("draft".to_string()));
  assert_eq!(output, r#""draft""#);
}

// number literal displays as the raw numeric string
#[test]
fn number_literal_typ_should_display_as_raw_number() {
  let output = render_literal_display_name(LitValue::Number("42".to_string()));
  assert_eq!(output, r#"42"#);
}

// bool literal displays as an unquoted keyword
#[test]
fn bool_literal_typ_should_display_as_unquoted_keyword() {
  let output = render_literal_display_name(LitValue::Bool(true));
  assert_eq!(output, r#"true"#);
}
