use super::super::utils::{format_typ, get_typ_field_typ, infer_field_typ};
use crate::db::derived::get_builtin_typs::get_lit_typ;
use crate::db::types::{LitValue, TdTypEnum};
use crate::tests::utils::fixture::load_vault_fixture;

/* method and field access on built-in types */

// to_string method on a number literal type should have signature () -> string
#[test]
fn number_to_string_field_should_return_func_typ() {
  let (db, _, _) = load_vault_fixture("typecheck/my_vault", "valid_person.td");
  let number_lit: TdTypEnum<'_> = get_lit_typ(&db, LitValue::Number("42".to_string())).into();
  let field_typ = get_typ_field_typ(&db, &number_lit, "to_string");
  let output = format_typ(&db, &field_typ);
  assert_eq!(output, r#"fn() -> string"#);
}

// method call result on a node should return string when calling to_string
#[test]
fn method_call_to_string_should_return_string_typ() {
  let output = infer_field_typ("typecheck/my_vault", "method_call.td", "result");
  assert_eq!(
    output,
    r#"type: string
diagnostics: (none)"#
  );
}
