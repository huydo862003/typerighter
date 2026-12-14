//! Derived queries for constructing builtin type singletons

use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use std::collections::{BTreeMap, HashSet};

use crate::db::types::typecheck::make_nullable;
use crate::db::types::{
  BuiltinSchemaKind, FuncSignature, LazyTyp, LitValue, Symbol, SymbolKind, TdBlobTyp, TdBoolObj,
  TdBoolTyp, TdDateTimeTyp, TdDateTyp, TdDictTyp, TdFuncTyp, TdIconTyp, TdListTyp, TdLitTyp,
  TdMathTyp, TdNeverTyp, TdNullObj, TdNullTyp, TdNumberTyp, TdObjTyp, TdProductTyp,
  TdSchemaMetaTyp, TdStringTyp, TdSumTyp, TdTimeTyp, TdTypEnum, TdTypTyp,
};

#[query_derived(TypedownDatabase)]
pub fn get_typ_typ<'db>(db: &'db TypedownDatabase) -> TdTypTyp<'db> {
  TdTypTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_obj_typ<'db>(db: &'db TypedownDatabase) -> TdObjTyp<'db> {
  TdObjTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_bool_typ<'db>(db: &'db TypedownDatabase) -> TdBoolTyp<'db> {
  TdBoolTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_string_typ<'db>(db: &'db TypedownDatabase) -> TdStringTyp<'db> {
  TdStringTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_number_typ<'db>(db: &'db TypedownDatabase) -> TdNumberTyp<'db> {
  TdNumberTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_list_typ<'db>(db: &'db TypedownDatabase) -> TdListTyp<'db> {
  TdListTyp::new(db, None)
}

#[query_derived(TypedownDatabase)]
pub fn get_dict_typ<'db>(db: &'db TypedownDatabase) -> TdDictTyp<'db> {
  TdDictTyp::new(db, None, None)
}

#[query_derived(TypedownDatabase)]
pub fn get_math_typ<'db>(db: &'db TypedownDatabase) -> TdMathTyp<'db> {
  TdMathTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_datetime_typ<'db>(db: &'db TypedownDatabase) -> TdDateTimeTyp<'db> {
  TdDateTimeTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_date_typ<'db>(db: &'db TypedownDatabase) -> TdDateTyp<'db> {
  TdDateTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_time_typ<'db>(db: &'db TypedownDatabase) -> TdTimeTyp<'db> {
  TdTimeTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_true<'db>(db: &'db TypedownDatabase) -> TdBoolObj<'db> {
  TdBoolObj::new(db, true)
}

#[query_derived(TypedownDatabase)]
pub fn get_false<'db>(db: &'db TypedownDatabase) -> TdBoolObj<'db> {
  TdBoolObj::new(db, false)
}

// Schema metatype: the type of all schema types
#[query_derived(TypedownDatabase)]
pub fn get_schema_meta_typ<'db>(db: &'db TypedownDatabase) -> TdSchemaMetaTyp<'db> {
  TdSchemaMetaTyp::new(db)
}

pub fn get_typ_typ_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::TypTyp))
}

pub fn get_schema_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::Schema))
}

pub fn get_string_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::String))
}

pub fn get_number_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::Number))
}

pub fn get_bool_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::Bool))
}

pub fn get_date_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::Date))
}

pub fn get_datetime_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::DateTime))
}

pub fn get_time_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::Time))
}

pub fn get_math_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::Math))
}

pub fn get_list_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::List))
}

pub fn get_dict_symbol(db: &TypedownDatabase) -> Symbol {
  Symbol::new(db, SymbolKind::BuiltinSchema(BuiltinSchemaKind::Dict))
}

#[query_derived(TypedownDatabase)]
pub fn get_icon_typ<'db>(db: &'db TypedownDatabase) -> TdIconTyp<'db> {
  TdIconTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_blob_typ<'db>(db: &'db TypedownDatabase) -> TdBlobTyp<'db> {
  TdBlobTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_null_typ<'db>(db: &'db TypedownDatabase) -> TdNullTyp<'db> {
  TdNullTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_never_typ<'db>(db: &'db TypedownDatabase) -> TdNeverTyp<'db> {
  TdNeverTyp::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_lit_typ<'db>(db: &'db TypedownDatabase, value: LitValue<'db>) -> TdLitTyp<'db> {
  TdLitTyp::new(db, value)
}

#[query_derived(TypedownDatabase)]
pub fn get_null_obj<'db>(db: &'db TypedownDatabase) -> TdNullObj<'db> {
  TdNullObj::new(db)
}

#[query_derived(TypedownDatabase)]
pub fn get_func_typ<'db>(
  db: &'db TypedownDatabase,
  signature: FuncSignature<'db>,
) -> TdFuncTyp<'db> {
  TdFuncTyp::new(db, signature)
}

#[query_derived(TypedownDatabase)]
pub fn get_sum_typ<'db>(db: &'db TypedownDatabase, members: Vec<LazyTyp<'db>>) -> TdSumTyp<'db> {
  fn flatten_sum_members<'db>(
    db: &'db TypedownDatabase,
    members: &[LazyTyp<'db>],
  ) -> Vec<LazyTyp<'db>> {
    fn recurse<'db>(
      db: &'db TypedownDatabase,
      members: &[LazyTyp<'db>],
      visited: &mut HashSet<TdSumTyp<'db>>,
      out: &mut Vec<LazyTyp<'db>>,
    ) {
      for member in members {
        if let Some(TdTypEnum::TdSumTyp(sum)) = member.as_eager() {
          if visited.insert(sum) {
            let sum_members: Vec<_> = sum.value(db).members.iter().cloned().collect();
            recurse(db, &sum_members, visited, out);
          }
        } else {
          out.push(member.clone());
        }
      }
    }

    let mut out = Vec::new();
    let mut visited = HashSet::new();
    recurse(db, members, &mut visited, &mut out);
    out
  }

  let flat = flatten_sum_members(db, &members);
  let flat_set: HashSet<LazyTyp> = flat.into_iter().collect();
  let input_set: HashSet<LazyTyp> = members.into_iter().collect();

  if flat_set != input_set {
    get_sum_typ(db, flat_set.into_iter().collect()).get()
  } else {
    TdSumTyp::new(db, input_set)
  }
}

// Built-in config type for typedown.yaml structural validation
#[query_derived(TypedownDatabase)]
pub fn get_config_typ<'db>(db: &'db TypedownDatabase) -> TdProductTyp<'db> {
  let string_typ: TdTypEnum = get_string_typ(db).get().into();
  let optional_string = make_nullable(db, string_typ.clone());

  let vault_fields = BTreeMap::from([(
    "root_dir".to_string(),
    LazyTyp::eager(optional_string.clone()),
  )]);
  let vault_typ: TdTypEnum = TdProductTyp::new(db, Some("vault".to_string()), vault_fields).into();

  let icon_typ: TdTypEnum = get_icon_typ(db).get().into();
  let optional_icon = make_nullable(db, icon_typ);

  let nav_item_fields = BTreeMap::from([
    ("title".to_string(), LazyTyp::eager(string_typ.clone())),
    ("link".to_string(), LazyTyp::eager(string_typ.clone())),
    ("icon".to_string(), LazyTyp::eager(optional_icon)),
  ]);
  let nav_item_typ: TdTypEnum = TdProductTyp::new(db, None, nav_item_fields).into();
  let nav_list_typ: TdTypEnum = TdListTyp::new(db, Some(LazyTyp::eager(nav_item_typ))).into();
  let optional_nav = make_nullable(db, nav_list_typ);

  let site_fields = BTreeMap::from([
    ("title".to_string(), LazyTyp::eager(optional_string.clone())),
    (
      "description".to_string(),
      LazyTyp::eager(optional_string.clone()),
    ),
    (
      "origin".to_string(),
      LazyTyp::eager(optional_string.clone()),
    ),
    ("lang".to_string(), LazyTyp::eager(optional_string.clone())),
    (
      "base_path".to_string(),
      LazyTyp::eager(optional_string.clone()),
    ),
    (
      "author".to_string(),
      LazyTyp::eager(optional_string.clone()),
    ),
    (
      "license".to_string(),
      LazyTyp::eager(optional_string.clone()),
    ),
    (
      "public_dir".to_string(),
      LazyTyp::eager(optional_string.clone()),
    ),
    ("nav".to_string(), LazyTyp::eager(optional_nav)),
  ]);
  let site_typ: TdTypEnum = TdProductTyp::new(db, Some("site".to_string()), site_fields).into();

  // theme.components is list[string | dict[string, string]]
  // String entries are folder paths, dict entries are explicit {name: source} mappings
  let dict_string_string: TdTypEnum = TdDictTyp::new(
    db,
    Some(LazyTyp::eager(string_typ.clone())),
    Some(LazyTyp::eager(string_typ.clone())),
  )
  .into();
  let component_item_typ = get_sum_typ(
    db,
    vec![
      LazyTyp::eager(string_typ.clone()),
      LazyTyp::eager(dict_string_string),
    ],
  )
  .get();
  let components_typ: TdTypEnum =
    TdListTyp::new(db, Some(LazyTyp::eager(component_item_typ.into()))).into();
  // theme.layout: string (component path) or { slots: dict[string, string] }

  let layout_slots_fields = BTreeMap::from([(
    "slots".to_string(),
    LazyTyp::eager(make_nullable(
      db,
      TdDictTyp::new(
        db,
        Some(LazyTyp::eager(string_typ.clone())),
        Some(LazyTyp::eager(string_typ.clone())),
      )
      .into(),
    )),
  )]);

  let layout_obj_typ: TdTypEnum =
    TdProductTyp::new(db, Some("layout".to_string()), layout_slots_fields).into();
  let layout_typ = {
    let null_typ: TdTypEnum = get_null_typ(db).get().into();
    let members = HashSet::from([
      LazyTyp::eager(string_typ.clone()),
      LazyTyp::eager(layout_obj_typ),
      LazyTyp::eager(null_typ),
    ]);
    TdSumTyp::new(db, members).into()
  };

  let theme_fields = BTreeMap::from([
    (
      "components".to_string(),
      LazyTyp::eager(make_nullable(db, components_typ)),
    ),
    ("layout".to_string(), LazyTyp::eager(layout_typ)),
  ]);
  let theme_typ: TdTypEnum = TdProductTyp::new(db, Some("theme".to_string()), theme_fields).into();

  let config_fields = BTreeMap::from([
    ("version".to_string(), LazyTyp::eager(string_typ.clone())),
    (
      "vault".to_string(),
      LazyTyp::eager(make_nullable(db, vault_typ)),
    ),
    // repo accepts string shorthand or { url, root? } object
    ("repo".to_string(), {
      let repo_fields = BTreeMap::from([
        ("url".to_string(), LazyTyp::eager(string_typ.clone())),
        ("root".to_string(), LazyTyp::eager(optional_string.clone())),
      ]);
      let repo_obj_typ: TdTypEnum =
        TdProductTyp::new(db, Some("repo".to_string()), repo_fields).into();
      let null_typ: TdTypEnum = get_null_typ(db).get().into();
      let members = HashSet::from([
        LazyTyp::eager(string_typ.clone()),
        LazyTyp::eager(repo_obj_typ),
        LazyTyp::eager(null_typ),
      ]);
      LazyTyp::eager(TdSumTyp::new(db, members).into())
    }),
    (
      "theme".to_string(),
      LazyTyp::eager(make_nullable(db, theme_typ)),
    ),
    (
      "site".to_string(),
      LazyTyp::eager(make_nullable(db, site_typ)),
    ),
  ]);

  TdProductTyp::new(db, Some("config".to_string()), config_fields)
}

#[cfg(test)]
mod tests;
