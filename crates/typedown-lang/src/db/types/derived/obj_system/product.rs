use std::collections::BTreeMap;
use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use super::base::{TdRuntimeObj, TdStaticTyp, TdTypTyp};
use super::null::TdNullObj;
use super::typecheck::{is_nullable, is_subtyp_of};
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::get_builtin_typs::get_obj_typ;
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::types::{LazyTyp, ProjectRedNode, Symbol};
use crate::db::utils::static_type::format_field_map;
use typedown_types::either::Either;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyDescriptor<'db> {
  pub field_typ: LazyTyp<'db>,
  pub default_value: Option<TdObjEnum<'db>>,
  pub computed_func: Option<Either<ProjectRedNode, TdObjEnum<'db>>>,
}

// Structural data bag with optional display name
#[query_derived(TypedownDatabase)]
pub struct TdProductTyp<'db> {
  pub name: Option<String>,
  pub fields: BTreeMap<IStr, LazyTyp<'db>>,
}

// Hash name + field keys (not field type values)

impl<'db> TdRuntimeObj<'db> for TdProductTyp<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    TdTypTyp::get(db).into()
  }

  #[inline]
  fn get_owned_field(&self, _db: &'db TypedownDatabase, _key: &str) -> Option<TdObjEnum<'db>> {
    None
  }

  #[inline]
  fn get_builtin_field(&self, _db: &'db TypedownDatabase, _key: &str) -> Option<TdObjEnum<'db>> {
    None
  }

  #[inline]
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    self.display_name(db)
  }
}

impl<'db> TdStaticTyp<'db> for TdProductTyp<'db> {
  #[inline]
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    if let Some(name) = self.value(db).name.clone() {
      return name;
    }
    format_field_map(db, &self.value(db).fields)
  }

  #[inline]
  fn runtime_typ(&self, _db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    None
  }

  #[inline]
  fn parent_typ(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    Some(get_obj_typ(db).get().into())
  }

  #[inline]
  fn get_fields(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, LazyTyp<'db>> {
    self.value(db).fields.clone()
  }
}

// Runtime instance of a product type, plain data bag
#[query_derived(TypedownDatabase)]
pub struct TdProductObj<'db> {
  pub product_typ: TdTypEnum<'db>,
  pub file_symbol: Option<Symbol>,
  pub builtins: BTreeMap<IStr, Either<ProjectRedNode, TdObjEnum<'db>>>,
  pub fields: BTreeMap<IStr, Either<ProjectRedNode, TdObjEnum<'db>>>,
}

// If file_symbol is present, hash only (product_type, file_symbol) for O(1)
// Otherwise fall back to hashing all fields

impl<'db> TdRuntimeObj<'db> for TdProductObj<'db> {
  #[inline]
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    self.value(db).product_typ.clone()
  }

  #[inline]
  fn get_owned_field(&self, db: &'db TypedownDatabase, key: &str) -> Option<TdObjEnum<'db>> {
    match self.value(db).fields.get(key).cloned() {
      Some(Either::Left(project_node)) => {
        let file_scope = get_file_runtime_scope(db, project_node.project, project_node.file).get();
        evaluate_node(db, project_node, file_scope)
          .get()
          .value(db)
          .value
          .clone()
      }
      Some(Either::Right(obj)) => Some(obj),
      None => Some(TdNullObj::get(db).into()),
    }
  }

  #[inline]
  fn get_builtin_field(&self, db: &'db TypedownDatabase, key: &str) -> Option<TdObjEnum<'db>> {
    match self.value(db).builtins.get(key).cloned() {
      Some(Either::Left(project_node)) => {
        let file_scope = get_file_runtime_scope(db, project_node.project, project_node.file).get();
        evaluate_node(db, project_node, file_scope)
          .get()
          .value(db)
          .value
          .clone()
      }
      Some(Either::Right(obj)) => Some(obj),
      None => None,
    }
  }

  #[inline]
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    self.get_typ(db).source_path(db)
  }
}

// Check if expected fields are compatible with actual fields
#[inline]
pub fn fields_compatible<'db>(
  db: &'db TypedownDatabase,
  expected_fields: &BTreeMap<IStr, LazyTyp<'db>>,
  actual_fields: &BTreeMap<IStr, LazyTyp<'db>>,
) -> bool {
  expected_fields.iter().all(|(name, expected_lazy)| {
    let optional = expected_lazy
      .resolve(db)
      .is_some_and(|typ| is_nullable(db, &typ));
    match actual_fields.get(name) {
      Some(actual_lazy) => {
        let Some(expected_typ) = expected_lazy.resolve(db) else {
          return false;
        };
        let Some(actual_typ) = actual_lazy.resolve(db) else {
          return false;
        };
        is_subtyp_of(db, &actual_typ, &expected_typ)
      }
      None => optional,
    }
  })
}

pub fn make_property_descriptors<'db>(
  _db: &'db TypedownDatabase,
  fields: BTreeMap<IStr, LazyTyp<'db>>,
) -> BTreeMap<IStr, PropertyDescriptor<'db>> {
  fields
    .into_iter()
    .map(|(key, value)| {
      (
        key,
        PropertyDescriptor {
          field_typ: value,
          default_value: None,
          computed_func: None,
        },
      )
    })
    .collect()
}
