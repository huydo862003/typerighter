use std::collections::BTreeMap;
use typedown_types::istr::IStr;

use crate::db::derived::get_builtin_typs::{get_func_typ, get_number_typ, get_string_typ};
use crate::db::types::derived::obj_system::TdFuncObj;
use crate::db::types::{
  FuncKind, FuncSignature, LazyTyp, NativeFuncKind, PROTOCOL_CALL, PROTOCOL_INDEX, TdSchemaTyp,
  TdStaticTyp, TdTypEnum,
};
use crate::db::{QueryStorage, TypedownDatabase};

/* dunder methods */

// custom container schema exposes __index__ and __call__ signatures from its vtable
#[test]
fn dunder_methods_should_expose_call_and_index_signatures() {
  let db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let string_typ: TdTypEnum<'_> = get_string_typ(&db).get().into();
  let signature = FuncSignature::new(
    &db,
    None,
    vec![LazyTyp::eager(string_typ.clone())],
    LazyTyp::eager(string_typ.clone()),
  );
  let index_func = TdFuncObj::new(
    &db,
    PROTOCOL_INDEX.to_string(),
    signature,
    FuncKind::Native(NativeFuncKind::ToStringMethod),
  );
  let call_func = TdFuncObj::new(
    &db,
    PROTOCOL_CALL.to_string(),
    signature,
    FuncKind::Native(NativeFuncKind::ToStringMethod),
  );

  let mut vtable = BTreeMap::new();
  vtable.insert(IStr::new(PROTOCOL_INDEX), index_func);
  vtable.insert(IStr::new(PROTOCOL_CALL), call_func);

  let schema_typ = TdSchemaTyp::new(
    &db,
    "CustomContainer".into(),
    BTreeMap::new(),
    BTreeMap::new(),
    vtable,
    None,
    None,
  );
  let schema_enum: TdTypEnum = schema_typ.into();

  let index_signature = schema_enum.index_typ(&db, &get_number_typ(&db).get().into());
  let call_result = schema_enum.call_typ(&db, vec![get_string_typ(&db).get().into()]);
  let index_matches = index_signature == Some(signature);
  let call_matches = call_result.signature == Some(signature);

  let index_descriptor = match index_signature {
    Some(signature) => {
      let func_typ: TdTypEnum = get_func_typ(&db, signature).get().into();
      func_typ.display_name(&db)
    }
    None => "none".to_string(),
  };
  let call_descriptor = match call_result.signature {
    Some(signature) => {
      let func_typ: TdTypEnum = get_func_typ(&db, signature).get().into();
      func_typ.display_name(&db)
    }
    None => "none".to_string(),
  };
  let call_diagnostics: Vec<String> = call_result
    .diagnostics
    .iter()
    .map(|kind| format!("{kind:?}"))
    .collect();

  let output = format!(
    r#"index_matches: {index_matches}
index_typ: {index_descriptor}
call_matches: {call_matches}
call_typ: {call_descriptor}
call_diagnostics: [{}]"#,
    call_diagnostics.join(", ")
  );

  assert_eq!(
    output,
    r#"index_matches: true
index_typ: fn(string) -> string
call_matches: true
call_typ: fn(string) -> string
call_diagnostics: []"#
  );
}
