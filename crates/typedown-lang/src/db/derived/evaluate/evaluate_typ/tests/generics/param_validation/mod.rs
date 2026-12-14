use crate::db::derived::get_builtin_typs::{get_number_typ, get_string_typ};
use crate::db::types::typecheck::validate_typ_params;
use crate::db::types::{
  Binder, BuiltinSchemaKind, LazyTyp, TdBoundVariableTyp, TdTypEnum, TypParams, Variance,
};
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::make_db;

/* generic type parameter validation */

// passing a type arg that violates its bound emits a TypArgBoundViolation diagnostic
#[test]
fn bounded_typ_param_should_emit_diagnostic_on_violation() {
  let db = make_db();
  let number_typ = TdTypEnum::from(get_number_typ(&db).get());
  let string_typ = TdTypEnum::from(get_string_typ(&db).get());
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
  let output = format_diagnostics(&diagnostics, None);
  assert_eq!(
    output,
    r#"[typ-arg-bound-violation] Type argument 'T0' violates bound 'number': got 'string'"#
  );
}
