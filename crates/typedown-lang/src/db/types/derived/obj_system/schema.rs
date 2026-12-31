use hashbrown::HashMap;
use std::collections::BTreeMap;
use typedown_incremental::query_derived;
use typedown_types::istr::IStr;

use super::base::{
  BUILTIN_TO_STRING, PROTOCOL_CALL, PROTOCOL_INDEX, TdRuntimeObj, TdStaticTyp, TdTypTyp,
};
use super::func::TdFuncObj;
use super::null::TdNullObj;
use super::product::{PropertyDescriptor, TdProductTyp};
use super::typecheck::substitute_bound_variables;
use super::{TdObjEnum, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::builtin_schemas::schema_meta_field::get_schema_meta_builtin_field_typ;
use crate::db::derived::builtin_schemas::schema_ssg_field::get_schema_ssg_builtin_field_typ;
use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::get_builtin_typs::{
  get_dict_typ, get_func_typ, get_icon_typ, get_null_typ, get_obj_typ, get_schema_meta_typ,
  get_string_typ, get_sum_typ,
};
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::derived::schema_prop::get_schema_prop_typ;
use crate::db::types::TypParams;
use crate::db::types::{
  FuncKind, FuncSignature, InstantiateResult, LazyTyp, NativeFuncKind, Project, ProjectRedNode,
  Symbol,
};
use crate::syntax::diagnostic::TdDiagnostic;
use typedown_types::either::Either;

// The metatype of all schema types
// schema is to TdSchemaType as type is to TdTypeType
#[query_derived(TypedownDatabase)]
pub struct TdSchemaMetaTyp<'db> {}

impl<'db> TdRuntimeObj<'db> for TdSchemaMetaTyp<'db> {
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
  fn source_path(&self, _db: &'db TypedownDatabase) -> String {
    "schema".to_string()
  }
}

impl<'db> TdStaticTyp<'db> for TdSchemaMetaTyp<'db> {
  #[inline]
  fn display_name(&self, _db: &'db TypedownDatabase) -> String {
    "schema".to_string()
  }

  #[inline]
  fn parent_typ(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    Some(TdTypTyp::get(db).into())
  }

  #[inline]
  fn get_fields(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, LazyTyp<'db>> {
    let properties_type = get_sum_typ(
      db,
      vec![
        LazyTyp::eager(
          get_dict_typ(db)
            .get()
            .instantiate(
              db,
              vec![
                LazyTyp::eager(get_string_typ(db).get().into()),
                LazyTyp::eager(get_schema_prop_typ(db).get().into()),
              ],
            )
            .value(db)
            .typ
            .clone(),
        ),
        LazyTyp::eager(TdTypEnum::TdNullTyp(get_null_typ(db).get())),
      ],
    )
    .get();
    BTreeMap::from([(
      IStr::new("properties"),
      LazyTyp::eager(TdTypEnum::TdSumTyp(properties_type)),
    )])
  }

  #[inline]
  fn is_typ(&self, _db: &'db TypedownDatabase) -> bool {
    true
  }

  #[inline]
  fn runtime_typ(&self, _db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    Some((*self).into())
  }
}

// Named opaque type with methods, construction, and nominal subtyping
// Analogous to a class in JS
#[query_derived(TypedownDatabase)]
pub struct TdSchemaTyp<'db> {
  pub name: String,
  pub builtins: BTreeMap<IStr, Either<ProjectRedNode, TdObjEnum<'db>>>,
  pub fields: BTreeMap<IStr, PropertyDescriptor<'db>>,
  pub vtable: BTreeMap<IStr, TdFuncObj<'db>>,
  pub parent: Option<TdTypEnum<'db>>,
  pub schema_typ_params: Option<TypParams<'db>>,
}

// Schema types are uniquely identified by name

impl<'db> TdRuntimeObj<'db> for TdSchemaTyp<'db> {
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    get_schema_meta_typ(db).get().into()
  }
  fn get_owned_field(&self, _db: &'db TypedownDatabase, _key: &str) -> Option<TdObjEnum<'db>> {
    None
  }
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
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    self.display_name(db)
  }
}

impl<'db> TdStaticTyp<'db> for TdSchemaTyp<'db> {
  fn display_name(&self, db: &'db TypedownDatabase) -> String {
    self.value(db).name.clone()
  }
  fn runtime_typ(&self, _db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    Some((*self).into())
  }
  fn parent_typ(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    self
      .value(db)
      .parent
      .clone()
      .or_else(|| Some(get_obj_typ(db).get().into()))
  }
  // Construct a schema instance from a product object
  fn construct(
    &self,
    db: &'db TypedownDatabase,
    project: Project,
    args: Vec<TdObjEnum<'db>>,
  ) -> Option<TdObjEnum<'db>> {
    let arg = args.into_iter().next()?;
    let product = arg.as_td_product_obj()?;
    let builtins = product.value(db).builtins.clone();
    let fields = product.value(db).fields.clone();
    Some(TdSchemaObj::new(db, (*self).into(), project, None, builtins, fields).into())
  }
  fn runtime_vtable(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, TdFuncObj<'db>> {
    let mut result = self
      .parent_typ(db)
      .map(|parent| parent.runtime_vtable(db))
      .unwrap_or_default();
    let signature = FuncSignature::new(
      db,
      None,
      vec![],
      LazyTyp::eager(get_string_typ(db).get().into()),
    );
    let to_string_func = TdFuncObj::new(
      db,
      BUILTIN_TO_STRING.to_string(),
      signature,
      FuncKind::Native(NativeFuncKind::ToStringMethod),
    );
    result
      .entry(IStr::new(BUILTIN_TO_STRING))
      .or_insert(to_string_func);
    result.extend(self.value(db).vtable.clone());
    result
  }
  fn static_vtable(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, TdTypEnum<'db>> {
    let mut result = self
      .parent_typ(db)
      .map(|parent| parent.static_vtable(db))
      .unwrap_or_default();
    let signature = FuncSignature::new(
      db,
      None,
      vec![],
      LazyTyp::eager(get_string_typ(db).get().into()),
    );
    let func_typ = get_func_typ(db, signature).get().into();
    result
      .entry(IStr::new(BUILTIN_TO_STRING))
      .or_insert(func_typ);
    for (name, func_obj) in self.value(db).vtable.clone() {
      result.insert(
        name,
        get_func_typ(db, func_obj.value(db).signature).get().into(),
      );
    }
    result
  }
  fn get_fields(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, LazyTyp<'db>> {
    // Include inherited fields from parent schema
    let mut result = self
      .value(db)
      .parent
      .clone()
      .map(|parent| parent.get_fields(db))
      .unwrap_or_default();
    result.extend(
      self
        .value(db)
        .fields
        .clone()
        .into_iter()
        .map(|(name, descriptor)| (name, descriptor.field_typ)),
    );
    result
  }
  fn is_typ(&self, _db: &'db TypedownDatabase) -> bool {
    true
  }
  fn arity(&self, db: &'db TypedownDatabase) -> usize {
    self
      .value(db)
      .schema_typ_params
      .map(|tp| tp.arity(db))
      .unwrap_or(0)
  }
  fn instantiate(
    &self,
    db: &'db TypedownDatabase,
    args: Vec<LazyTyp<'db>>,
  ) -> InstantiateResult<'db> {
    let self_type: TdTypEnum = (*self).into();
    let Some(typ_params) = self.value(db).schema_typ_params else {
      return InstantiateResult::new(db, self_type, vec![]);
    };
    let params = &typ_params.value(db).params;
    if params.is_empty() {
      return InstantiateResult::new(db, self_type, vec![]);
    }
    let target_binder = (params[0]).value(db).binder.clone();
    let bindings: HashMap<usize, LazyTyp<'db>> = params
      .iter()
      .map(|bound| (bound).value(db).offset)
      .zip(args.iter().cloned())
      .collect();
    let substituted = substitute_bound_variables(db, &self_type, &target_binder, &bindings);
    InstantiateResult::new(db, substituted, vec![])
  }
}

impl<'db> TdSchemaTyp<'db> {
  // The argument type for construct: product | self
  pub fn construct_arg_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    let product: TdTypEnum = TdProductTyp::new(db, None, self.get_fields(db)).into();
    let schema: TdTypEnum = (*self).into();
    get_sum_typ(db, vec![LazyTyp::eager(product), LazyTyp::eager(schema)])
      .get()
      .into()
  }

  // Resolve the declared type of a built-in underscore-prefixed field
  pub fn builtin_field_typ(db: &'db TypedownDatabase, name: &str) -> Option<TdTypEnum<'db>> {
    let null_typ = LazyTyp::eager(get_null_typ(db).get().into());
    match name {
      "_label" => {
        let string_typ = LazyTyp::eager(get_string_typ(db).get().into());
        Some(get_sum_typ(db, vec![string_typ, null_typ]).get().into())
      }
      "_icon" => {
        let icon_typ = LazyTyp::eager(get_icon_typ(db).get().into());
        Some(get_sum_typ(db, vec![icon_typ, null_typ]).get().into())
      }
      "_type" => Some(get_schema_meta_typ(db).get().into()),
      "_extends" => Some(get_schema_meta_typ(db).get().into()),
      "_meta" => {
        let meta_typ = LazyTyp::eager(get_schema_meta_builtin_field_typ(db).get().into());
        Some(get_sum_typ(db, vec![meta_typ, null_typ]).get().into())
      }
      "_ssg" => {
        let ssg_typ = LazyTyp::eager(get_schema_ssg_builtin_field_typ(db).get().into());
        Some(get_sum_typ(db, vec![ssg_typ, null_typ]).get().into())
      }
      _ => None,
    }
  }
}

// Runtime instance of a schema type, with computed fields, defaults, and methods
#[query_derived(TypedownDatabase)]
pub struct TdSchemaObj<'db> {
  pub schema: TdTypEnum<'db>,
  pub project: Project,
  pub file_symbol: Option<Symbol>,
  pub builtins: BTreeMap<IStr, Either<ProjectRedNode, TdObjEnum<'db>>>,
  // WARNING: only contains explicitly set fields, not computed fields or defaults
  // Use get_owned_field() to access fields with computed/default fallback
  pub fields: BTreeMap<IStr, Either<ProjectRedNode, TdObjEnum<'db>>>,
}

// If file_symbol is present, hash only (schema, file_symbol) for O(1)
// Otherwise fall back to hashing all fields

impl<'db> TdRuntimeObj<'db> for TdSchemaObj<'db> {
  fn get_typ(&self, db: &'db TypedownDatabase) -> TdTypEnum<'db> {
    self.value(db).schema.clone()
  }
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
      // Missing fields: check schema for computed/default, then null
      None => {
        if let Some(schema_typ) = self.value(db).schema.as_td_schema_typ()
          && let Some(prop_descriptor) = schema_typ.value(db).fields.get(key)
        {
          let computed_obj = match &prop_descriptor.computed_func {
            Some(Either::Left(node)) => {
              let scope = get_file_runtime_scope(db, node.project, node.file).get();
              evaluate_node(db, node.clone(), scope)
                .get()
                .value(db)
                .value
                .clone()
            }
            Some(Either::Right(obj)) => Some(obj.clone()),
            None => None,
          };
          if let Some(ref computed_enum) = computed_obj
            && let Some(func_obj) = computed_enum.as_td_func_obj()
            && let Ok(result_value) =
              func_obj.call(db, self.value(db).project, None, vec![(*self).into()])
          {
            return Some(result_value);
          }
          if let Some(ref definition_obj) = prop_descriptor.default_value {
            return Some(definition_obj.clone());
          }
        }
        Some(TdNullObj::get(db).into())
      }
    }
  }
  fn get_builtin_field(&self, db: &'db TypedownDatabase, key: &str) -> Option<TdObjEnum<'db>> {
    // Check instance builtins first
    if let Some(entry) = self.value(db).builtins.get(key).cloned() {
      return match entry {
        Either::Left(project_node) => {
          let file_scope =
            get_file_runtime_scope(db, project_node.project, project_node.file).get();
          evaluate_node(db, project_node, file_scope)
            .get()
            .value(db)
            .value
            .clone()
        }
        Either::Right(obj) => Some(obj),
      };
    }
    // Fall back to schema type for _icon default
    if key == "_icon" {
      return self.value(db).schema.get_builtin_field(db, key);
    }
    None
  }
  fn source_path(&self, db: &'db TypedownDatabase) -> String {
    self.get_typ(db).source_path(db)
  }
  fn index(&self, db: &'db TypedownDatabase, key: &TdObjEnum<'db>) -> Option<TdObjEnum<'db>> {
    let this: TdObjEnum = (*self).into();
    self
      .lookup_method(db, PROTOCOL_INDEX)?
      .call(db, self.value(db).project, Some(this), vec![key.clone()])
      .ok()
  }
  fn call(
    &self,
    db: &'db TypedownDatabase,
    project: Project,
    this: Option<TdObjEnum<'db>>,
    args: Vec<TdObjEnum<'db>>,
  ) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
    let Some(func) = self.lookup_method(db, PROTOCOL_CALL) else {
      return Err(vec![]);
    };
    func.call(db, project, this, args)
  }
}

// Memoized wrapper so computed closures (which may do vault queries) are evaluated once per object
#[query_derived(TypedownDatabase)]
struct ResolvedFields<'db> {
  fields: BTreeMap<IStr, TdObjEnum<'db>>,
}

#[query_derived(TypedownDatabase)]
fn resolve_all_fields<'db>(
  db: &'db TypedownDatabase,
  schema_obj: TdSchemaObj<'db>,
) -> ResolvedFields<'db> {
  let mut result = BTreeMap::new();
  for (key, entry) in schema_obj.value(db).fields.iter() {
    let obj = match entry.clone() {
      Either::Left(node) => {
        let scope = get_file_runtime_scope(db, node.project, node.file).get();
        evaluate_node(db, node, scope).get().value(db).value.clone()
      }
      Either::Right(obj) => Some(obj),
    };
    if let Some(obj) = obj {
      result.insert(key.clone(), obj);
    }
  }
  if let Some(schema_typ) = schema_obj.value(db).schema.as_td_schema_typ() {
    for (key, descriptor) in schema_typ.value(db).fields.iter() {
      if !result.contains_key(key)
        && (descriptor.computed_func.is_some() || descriptor.default_value.is_some())
        && let Some(value) = schema_obj.get_owned_field(db, key.as_ref())
      {
        result.insert(key.clone(), value);
      }
    }
  }
  ResolvedFields::new(db, result)
}

impl<'db> TdSchemaObj<'db> {
  // Instance fields + computed/default fields from the schema's property descriptors
  pub fn all_fields(&self, db: &'db TypedownDatabase) -> BTreeMap<IStr, TdObjEnum<'db>> {
    resolve_all_fields(db, *self).get().value(db).fields.clone()
  }
}
