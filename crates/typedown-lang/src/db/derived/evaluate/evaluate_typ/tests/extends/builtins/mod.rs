use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::types::derived::obj_system::{TdRuntimeObj, TdStaticTyp};
use crate::tests::utils::fixture::load_local_vault;
use typedown_types::istr::IStr;

/* extends builtin fields */

// schema with _extends should have _extends accessible via get_builtin_field
#[test]
fn extends_builtin_field_should_resolve_to_parent_schema() {
  let (db, project, file) =
    load_local_vault(file!(), "../fixtures/extends_vault", "_types/Extended.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let typ = evaluate_typ(&db, symbol)
    .value(&db)
    .typ
    .clone()
    .expect("typ");
  let schema_typ = typ.as_td_schema_typ().expect("schema typ");
  let extends_field = schema_typ.get_builtin_field(&db, IStr::constant_builtin_extends());
  assert_eq!(
    extends_field
      .as_ref()
      .and_then(|obj| obj.as_td_typ_obj().map(|typ| typ.display_name(&db))),
    Some("Base".to_string()),
  );
}

// schema without _extends should return None for get_builtin_field
#[test]
fn extends_builtin_field_should_be_none_for_base_schema() {
  let (db, project, file) =
    load_local_vault(file!(), "../fixtures/extends_vault", "_types/Base.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let typ = evaluate_typ(&db, symbol)
    .value(&db)
    .typ
    .clone()
    .expect("typ");
  let schema_typ = typ.as_td_schema_typ().expect("schema typ");
  let extends_field = schema_typ.get_builtin_field(&db, IStr::constant_builtin_extends());
  assert!(extends_field.is_none());
}
