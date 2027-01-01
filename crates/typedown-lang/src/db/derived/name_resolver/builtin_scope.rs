use std::collections::BTreeMap;

use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::{
  get_bool_symbol, get_date_symbol, get_datetime_symbol, get_dict_symbol, get_list_symbol,
  get_math_symbol, get_number_symbol, get_schema_symbol, get_string_symbol, get_time_symbol,
  get_typ_typ_symbol,
};
use crate::db::types::{BuiltinGlobalKind, BuiltinMacroKind, Symbol, SymbolKind};

#[query_derived(TypedownDatabase)]
pub struct BuiltinScopeMembers<'db> {
  pub members: BTreeMap<IStr, Symbol>,
}

#[query_derived(TypedownDatabase)]
pub fn builtin_scope<'db>(db: &'db TypedownDatabase) -> BuiltinScopeMembers<'db> {
  let members = BTreeMap::from([
    (IStr::constant_schema(), get_schema_symbol(db)),
    (IStr::constant_string(), get_string_symbol(db)),
    (IStr::constant_number(), get_number_symbol(db)),
    (IStr::constant_boolean(), get_bool_symbol(db)),
    (IStr::constant_date(), get_date_symbol(db)),
    (IStr::constant_datetime(), get_datetime_symbol(db)),
    (IStr::constant_time(), get_time_symbol(db)),
    (IStr::constant_list(), get_list_symbol(db)),
    (IStr::constant_dict(), get_dict_symbol(db)),
    (IStr::constant_math(), get_math_symbol(db)),
    (IStr::constant_type(), get_typ_typ_symbol(db)),
    (
      IStr::constant_fref(),
      Symbol::new(db, SymbolKind::BuiltinMacro(BuiltinMacroKind::Fref)),
    ),
    (
      IStr::constant_vault(),
      Symbol::new(db, SymbolKind::BuiltinGlobal(BuiltinGlobalKind::Vault)),
    ),
    (
      IStr::constant_icon(),
      Symbol::new(db, SymbolKind::BuiltinGlobal(BuiltinGlobalKind::Icon)),
    ),
  ]);
  BuiltinScopeMembers::new(db, members)
}
