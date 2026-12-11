//! evaluate::utils test helpers

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use crate::db::derived::evaluate::utils::construct_from_node;
use crate::db::derived::get_builtin_typs::{
  get_bool_typ, get_dict_typ, get_list_typ, get_lit_typ, get_never_typ, get_null_typ,
  get_number_typ, get_string_typ, get_sum_typ, get_typ_typ,
};
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::derived::obj_system::TdFuncObj;
use crate::db::types::{
  File, FileHandle, FileMetadata, FuncKind, FuncSignature, LazyTyp, LitValue, NativeFuncKind,
  PROTOCOL_CALL, PROTOCOL_INDEX, Project, TdProductTyp, TdSchemaTyp, TdStaticTyp, TdTypEnum,
};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::tests::utils::diagnostic::render_diagnostics_section;
use crate::tests::utils::obj::render_obj;
use crate::tests::utils::typ::render_typ;

pub(super) fn make_db() -> TypedownDatabase {
  TypedownDatabase {
    storage: QueryStorage::default(),
  }
}

pub(super) fn render_runtime_typ_mappings() -> String {
  let db = make_db();
  let string_typ: TdTypEnum = get_string_typ(&db).into();
  let number_typ: TdTypEnum = get_number_typ(&db).into();
  let bool_typ: TdTypEnum = get_bool_typ(&db).into();
  let list_typ: TdTypEnum = get_list_typ(&db).into();
  let dict_typ: TdTypEnum = get_dict_typ(&db).into();
  let null_typ: TdTypEnum = get_null_typ(&db).into();
  let typ_typ_value: TdTypEnum = get_typ_typ(&db).into();
  let never_typ: TdTypEnum = get_never_typ(&db).into();
  let product_typ: TdTypEnum = TdProductTyp::new(&db, None, BTreeMap::new()).into();
  let sum_typ: TdTypEnum = get_sum_typ(
    &db,
    vec![
      LazyTyp::eager(string_typ.clone()),
      LazyTyp::eager(number_typ.clone()),
    ],
  )
  .into();
  let list_string: TdTypEnum = get_list_typ(&db)
    .instantiate(&db, vec![LazyTyp::eager(string_typ.clone())])
    .value(&db)
    .typ
    .clone();
  let dict_string_number: TdTypEnum = get_dict_typ(&db)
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
      get_lit_typ(&db, LitValue::String("hello".into())).into(),
    ),
    (
      "lit_number",
      get_lit_typ(&db, LitValue::Number("42".into())).into(),
    ),
    ("lit_bool", get_lit_typ(&db, LitValue::Bool(true)).into()),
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

  cases
    .into_iter()
    .map(|(label, typ)| {
      let resolved = match typ.runtime_typ(&db) {
        Some(runtime) => format!("Some({})", render_typ(&db, &runtime)),
        None => "None".to_string(),
      };
      format!("{label} -> {resolved}")
    })
    .collect::<Vec<_>>()
    .join("\n")
}

pub(super) fn render_non_constructible_and_literal(content: &str) -> String {
  let mut db = make_db();
  let sum_typ: TdTypEnum<'_> = get_sum_typ(
    &db,
    vec![
      LazyTyp::eager(get_string_typ(&db).into()),
      LazyTyp::eager(get_number_typ(&db).into()),
    ],
  )
  .into();
  let never_typ: TdTypEnum = get_never_typ(&db).into();

  let sum_runtime = match sum_typ.runtime_typ(&db) {
    Some(runtime) => format!("Some({})", render_typ(&db, &runtime)),
    None => "None".to_string(),
  };
  let never_runtime = match never_typ.runtime_typ(&db) {
    Some(runtime) => format!("Some({})", render_typ(&db, &runtime)),
    None => "None".to_string(),
  };

  let file = File::new(
    &mut db,
    FileHandle::Content(
      PathBuf::from("test.td"),
      content.to_string(),
      FileMetadata::default(),
    ),
  );
  let project = Project::new(&mut db, PathBuf::from("/vault"), HashMap::new(), None);
  let root_node = parse_file(&db, project, file).value(&db).ast.clone();

  let mut diagnostics = vec![];
  let scope = get_file_runtime_scope(&db, project, file);
  let obj = construct_from_node(&db, root_node, scope, &mut diagnostics);
  let obj_str = match obj {
    Some(value) => format!(
      "Some({})",
      render_obj(&db, &value, &mut HashSet::new(), false)
    ),
    None => "None".to_string(),
  };

  format!(
    "sum_runtime: {sum_runtime}\nnever_runtime: {never_runtime}\nobj: {obj_str}\n{}",
    render_diagnostics_section(&diagnostics)
  )
}

pub(super) fn render_dunder_method_signatures() -> String {
  let db = make_db();
  let string_typ: TdTypEnum<'_> = get_string_typ(&db).into();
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
  vtable.insert(PROTOCOL_INDEX.to_string(), index_func);
  vtable.insert(PROTOCOL_CALL.to_string(), call_func);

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

  let index_sig = schema_enum.index_typ(&db, &get_number_typ(&db).into());
  let call_result = schema_enum.call_typ(&db, vec![get_string_typ(&db).into()]);
  let index_matches = index_sig == Some(signature);
  let call_matches = call_result.signature == Some(signature);

  let index_desc = match index_sig {
    Some(sig) => {
      let func_typ: TdTypEnum = crate::db::derived::get_builtin_typs::get_func_typ(&db, sig).into();
      func_typ.display_name(&db)
    }
    None => "none".to_string(),
  };
  let call_desc = match call_result.signature {
    Some(sig) => {
      let func_typ: TdTypEnum = crate::db::derived::get_builtin_typs::get_func_typ(&db, sig).into();
      func_typ.display_name(&db)
    }
    None => "none".to_string(),
  };
  let call_diags: Vec<String> = call_result
    .diagnostics
    .iter()
    .map(|kind| format!("{kind:?}"))
    .collect();

  format!(
    "index_matches: {index_matches}\nindex_typ: {index_desc}\ncall_matches: {call_matches}\ncall_typ: {call_desc}\ncall_diagnostics: [{}]",
    call_diags.join(", ")
  )
}
