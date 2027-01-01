use super::TdObjEnum;
use super::base::TdRuntimeObj;
use super::builtin_schemas::node_set::{NodeSetPlan, materialize_as_list};
use super::string::TdStringObj;
use crate::db::TypedownDatabase;
use crate::db::types::{
  Project, ProjectRedNode, RuntimeScope, TdBoolObj, TdNodeSetObj, TdNullObj, TdNumberObj,
};
use crate::syntax::diagnostic::TdDiagnostic;
use strum::FromRepr;
use typedown_types::either::Either;
use typedown_types::istr::IStr;

pub type NativeFunc<'db> = fn(
  &'db TypedownDatabase,
  Project,
  Option<TdObjEnum<'db>>,
  Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr)]
#[repr(u8)]
pub enum NativeFuncKind {
  ToStringMethod = 0,
  NodeSetFromVault = 1,
  NodeSetFilter = 2,
  NodeSetFollow = 3,
  NodeSetFollowBack = 4,
  NodeSetToList = 5,
  NodeSetFirst = 6,
  NodeSetCount = 7,
  NodeSetContains = 8,
  NodeSetFromNode = 9,
}

impl NativeFuncKind {
  #[inline]
  pub fn resolve<'db>(self) -> NativeFunc<'db> {
    match self {
      NativeFuncKind::ToStringMethod => to_string_method as NativeFunc<'db>,
      NativeFuncKind::NodeSetFromVault => node_set_from_vault as NativeFunc<'db>,
      NativeFuncKind::NodeSetFilter => node_set_filter as NativeFunc<'db>,
      NativeFuncKind::NodeSetFollow => node_set_follow as NativeFunc<'db>,
      NativeFuncKind::NodeSetFollowBack => node_set_follow_back as NativeFunc<'db>,
      NativeFuncKind::NodeSetToList => node_set_to_list as NativeFunc<'db>,
      NativeFuncKind::NodeSetFirst => node_set_first as NativeFunc<'db>,
      NativeFuncKind::NodeSetCount => node_set_count as NativeFunc<'db>,
      NativeFuncKind::NodeSetContains => node_set_contains as NativeFunc<'db>,
      NativeFuncKind::NodeSetFromNode => node_set_from_node as NativeFunc<'db>,
    }
  }
}

#[inline]
fn to_string_method<'db>(
  db: &'db TypedownDatabase,
  _project: Project,
  this: Option<TdObjEnum<'db>>,
  _args: Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
  let Some(this) = this else {
    return Err(vec![]);
  };
  // avoid IStr -> String -> IStr roundtrip when the value is already a string
  if let Some(string_obj) = this.as_td_string_obj() {
    return Ok((*string_obj).into());
  }
  Ok(TdStringObj::new(db, IStr::new(&this.to_display_string(db))).into())
}

/* Builder operations */

#[inline]
fn node_set_from_node<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  _this: Option<TdObjEnum<'db>>,
  args: Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
  let Some(node) = args.into_iter().next() else {
    return Err(vec![]);
  };
  Ok(TdNodeSetObj::new(db, project, NodeSetPlan::Eager(vec![node])).into())
}

#[inline]
fn node_set_from_vault<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  _this: Option<TdObjEnum<'db>>,
  args: Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
  let schema_typ = args
    .first()
    .and_then(|arg| arg.as_td_typ_obj())
    .and_then(|typ| typ.as_td_schema_typ())
    .copied();

  let Some(schema_typ) = schema_typ else {
    return Ok(TdNodeSetObj::new(db, project, NodeSetPlan::Eager(vec![])).into());
  };

  let where_func = args
    .get(1)
    .filter(|arg| !arg.is_td_null_obj())
    .and_then(|arg| arg.as_td_dict_obj())
    .and_then(|dict| dict.get_owned_field(db, IStr::constant_where()))
    .and_then(|field| field.into_td_func_obj().ok());

  Ok(
    TdNodeSetObj::new(
      db,
      project,
      NodeSetPlan::FromNodes {
        schema_typ,
        where_func,
      },
    )
    .into(),
  )
}

#[inline]
fn node_set_filter<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  this: Option<TdObjEnum<'db>>,
  args: Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
  let Some(TdObjEnum::TdNodeSetObj(source)) = this else {
    return Err(vec![]);
  };
  let Some(where_func) = args.first().and_then(|arg| arg.as_td_func_obj()).copied() else {
    return Err(vec![]);
  };
  Ok(TdNodeSetObj::new(db, project, NodeSetPlan::Filter { source, where_func }).into())
}

#[inline]
fn node_set_follow<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  this: Option<TdObjEnum<'db>>,
  args: Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
  let Some(TdObjEnum::TdNodeSetObj(source)) = this else {
    return Err(vec![]);
  };
  let Some(field_name) = args
    .first()
    .and_then(|arg| arg.as_td_string_obj())
    .map(|string_obj| string_obj.value(db).value.clone())
  else {
    return Err(vec![]);
  };
  let where_func = args
    .get(1)
    .filter(|arg| !arg.is_td_null_obj())
    .and_then(|arg| arg.as_td_dict_obj())
    .and_then(|dict| dict.get_owned_field(db, IStr::constant_where()))
    .and_then(|field| field.into_td_func_obj().ok());
  Ok(
    TdNodeSetObj::new(
      db,
      project,
      NodeSetPlan::Follow {
        source,
        field_name,
        where_func,
      },
    )
    .into(),
  )
}

// follow_back(source_schema, field_name) on node_set
// First arg is the source schema type, second is the field name string
#[inline]
fn node_set_follow_back<'db>(
  db: &'db TypedownDatabase,
  project: Project,
  this: Option<TdObjEnum<'db>>,
  args: Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
  let Some(TdObjEnum::TdNodeSetObj(source)) = this else {
    return Err(vec![]);
  };
  let Some(search_schema) = args
    .first()
    .and_then(|arg| arg.as_td_typ_obj())
    .and_then(|typ| typ.as_td_schema_typ())
    .copied()
  else {
    return Err(vec![]);
  };
  let Some(field_name) = args
    .get(1)
    .and_then(|arg| arg.as_td_string_obj())
    .map(|string_obj| string_obj.value(db).value.clone())
  else {
    return Err(vec![]);
  };
  Ok(
    TdNodeSetObj::new(
      db,
      project,
      NodeSetPlan::FollowBack {
        source,
        field_name,
        search_schema,
      },
    )
    .into(),
  )
}

/* Terminal operations */

#[inline]
fn node_set_to_list<'db>(
  db: &'db TypedownDatabase,
  _project: Project,
  this: Option<TdObjEnum<'db>>,
  _args: Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
  let Some(TdObjEnum::TdNodeSetObj(node_set)) = this else {
    return Err(vec![]);
  };
  Ok(materialize_as_list(db, node_set).into())
}

#[inline]
fn node_set_first<'db>(
  db: &'db TypedownDatabase,
  _project: Project,
  this: Option<TdObjEnum<'db>>,
  _args: Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
  let Some(TdObjEnum::TdNodeSetObj(node_set)) = this else {
    return Err(vec![]);
  };
  let first = materialize_as_list(db, node_set)
    .value(db)
    .items
    .clone()
    .into_iter()
    .find_map(|entry| match entry {
      Either::Right(obj) => Some(obj),
      Either::Left(_) => None,
    });
  Ok(first.unwrap_or_else(|| TdNullObj::get(db).into()))
}

#[inline]
fn node_set_count<'db>(
  db: &'db TypedownDatabase,
  _project: Project,
  this: Option<TdObjEnum<'db>>,
  _args: Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
  let Some(TdObjEnum::TdNodeSetObj(node_set)) = this else {
    return Err(vec![]);
  };
  Ok(
    TdNumberObj::new(
      db,
      materialize_as_list(db, node_set).value(db).items.len() as f64,
    )
    .into(),
  )
}

#[inline]
fn node_set_contains<'db>(
  db: &'db TypedownDatabase,
  _project: Project,
  this: Option<TdObjEnum<'db>>,
  args: Vec<TdObjEnum<'db>>,
) -> Result<TdObjEnum<'db>, Vec<TdDiagnostic>> {
  let Some(TdObjEnum::TdNodeSetObj(node_set)) = this else {
    return Err(vec![]);
  };
  let Some(target) = args.first() else {
    return Err(vec![]);
  };
  let target_id = target.as_id();
  let found = materialize_as_list(db, node_set)
    .value(db)
    .items
    .clone()
    .into_iter()
    .filter_map(|entry| match entry {
      Either::Right(obj) => Some(obj),
      Either::Left(_) => None,
    })
    .any(|node| node.as_id() == target_id);
  Ok(TdBoolObj::new(db, found).into())
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FuncKind<'db> {
  Native(NativeFuncKind),
  UserDefined(ProjectRedNode, RuntimeScope<'db>),
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::db::QueryStorage;
  use crate::db::types::TdNodeSetObj;
  use crate::tests::utils::fixture::make_number_obj;
  use std::path::PathBuf;
  use typedown_types::HashMap;

  fn make_db() -> (TypedownDatabase, Project) {
    let mut db = TypedownDatabase {
      storage: QueryStorage::default(),
    };
    let project = Project::new(&mut db, PathBuf::from("/test"), HashMap::default(), None);
    (db, project)
  }

  fn make_node_set<'db>(
    db: &'db TypedownDatabase,
    project: Project,
    nodes: Vec<TdObjEnum<'db>>,
  ) -> TdObjEnum<'db> {
    TdNodeSetObj::new(db, project, NodeSetPlan::Eager(nodes)).into()
  }

  /* to_string native func */

  // to_string with a valid this succeeds, with no this returns an error
  #[test]
  fn to_string_method_should_require_this() {
    let (db, project) = make_db();
    let native_func = NativeFuncKind::ToStringMethod.resolve();
    let number_obj: TdObjEnum = make_number_obj(&db, 42.0_f64.to_bits()).into();

    let result_with_this = native_func(&db, project, Some(number_obj), vec![]);
    assert!(result_with_this.is_ok());
    assert_eq!(
      result_with_this.unwrap().to_display_string(&db),
      "42".to_string()
    );

    let result_no_this = native_func(&db, project, None, vec![]);
    assert!(result_no_this.is_err());
  }

  /* node set terminal operations */

  // count returns the number of nodes in the eager set
  #[test]
  fn node_set_count_should_return_node_count() {
    let (db, project) = make_db();
    let n1: TdObjEnum = make_number_obj(&db, 1.0_f64.to_bits()).into();
    let n2: TdObjEnum = make_number_obj(&db, 2.0_f64.to_bits()).into();
    let node_set = make_node_set(&db, project, vec![n1, n2]);

    let result = NativeFuncKind::NodeSetCount.resolve()(&db, project, Some(node_set), vec![]);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().to_display_string(&db), "2");
  }

  // first returns the first node in a non-empty eager set
  #[test]
  fn node_set_first_should_return_first_node() {
    let (db, project) = make_db();
    let n1: TdObjEnum = make_number_obj(&db, 1.0_f64.to_bits()).into();
    let n2: TdObjEnum = make_number_obj(&db, 2.0_f64.to_bits()).into();
    let node_set = make_node_set(&db, project, vec![n1, n2]);

    let result = NativeFuncKind::NodeSetFirst.resolve()(&db, project, Some(node_set), vec![]);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().to_display_string(&db), "1");
  }

  // contains returns true when the target node is in the set
  #[test]
  fn node_set_contains_should_return_true_for_member() {
    let (db, project) = make_db();
    let n1: TdObjEnum = make_number_obj(&db, 1.0_f64.to_bits()).into();
    let node_set = make_node_set(&db, project, vec![n1.clone()]);

    let result = NativeFuncKind::NodeSetContains.resolve()(&db, project, Some(node_set), vec![n1]);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().to_display_string(&db), "true");
  }

  // contains returns false when the target node is not in the set
  #[test]
  fn node_set_contains_should_return_false_for_non_member() {
    let (db, project) = make_db();
    let n1: TdObjEnum = make_number_obj(&db, 1.0_f64.to_bits()).into();
    let n2: TdObjEnum = make_number_obj(&db, 2.0_f64.to_bits()).into();
    let node_set = make_node_set(&db, project, vec![n1]);

    let result = NativeFuncKind::NodeSetContains.resolve()(&db, project, Some(node_set), vec![n2]);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().to_display_string(&db), "false");
  }

  // to_list materializes the eager node set into a list object
  #[test]
  fn node_set_to_list_should_produce_list_with_all_nodes() {
    let (db, project) = make_db();
    let n1: TdObjEnum = make_number_obj(&db, 1.0_f64.to_bits()).into();
    let n2: TdObjEnum = make_number_obj(&db, 2.0_f64.to_bits()).into();
    let node_set = make_node_set(&db, project, vec![n1, n2]);

    let result = NativeFuncKind::NodeSetToList.resolve()(&db, project, Some(node_set), vec![]);
    assert!(result.is_ok());
    let list = result.unwrap();
    assert!(list.is_td_list_obj());
    let list_obj = list.as_td_list_obj().unwrap();
    assert_eq!(list_obj.value(&db).items.clone().len(), 2);
  }

  /* missing this argument errors */

  // terminal ops (count, first, to_list) require a this argument
  #[test]
  fn node_set_terminal_ops_should_error_without_this() {
    let (db, project) = make_db();
    for kind in [
      NativeFuncKind::NodeSetCount,
      NativeFuncKind::NodeSetFirst,
      NativeFuncKind::NodeSetToList,
    ] {
      let result = kind.resolve()(&db, project, None, vec![]);
      assert!(result.is_err(), "{kind:?} should err with no this");
    }
  }

  // builder ops (filter, follow, follow_back) require a this argument
  #[test]
  fn node_set_builder_ops_should_error_without_this() {
    let (db, project) = make_db();
    for kind in [
      NativeFuncKind::NodeSetFilter,
      NativeFuncKind::NodeSetFollow,
      NativeFuncKind::NodeSetFollowBack,
    ] {
      let result = kind.resolve()(&db, project, None, vec![]);
      assert!(result.is_err(), "{kind:?} should err with no this");
    }
  }

  /* multi-terminal consistency */

  // count and to_list called on the same node set must agree on length
  #[test]
  fn node_set_should_produce_consistent_results_across_terminal_ops() {
    let (db, project) = make_db();
    let n1: TdObjEnum = make_number_obj(&db, 1.0_f64.to_bits()).into();
    let n2: TdObjEnum = make_number_obj(&db, 2.0_f64.to_bits()).into();
    let node_set = make_node_set(&db, project, vec![n1, n2]);

    let count =
      NativeFuncKind::NodeSetCount.resolve()(&db, project, Some(node_set.clone()), vec![]);
    let list = NativeFuncKind::NodeSetToList.resolve()(&db, project, Some(node_set), vec![]);

    assert_eq!(count.unwrap().to_display_string(&db), "2");
    assert_eq!(
      list
        .unwrap()
        .as_td_list_obj()
        .unwrap()
        .value(&db)
        .items
        .clone()
        .len(),
      2
    );
  }

  /* filter argument validation */

  // filter errors on a non-node-set this or a missing predicate argument
  #[test]
  fn node_set_filter_should_error_on_wrong_this_or_missing_predicate() {
    let (db, project) = make_db();
    let n1: TdObjEnum = make_number_obj(&db, 1.0_f64.to_bits()).into();
    let node_set = make_node_set(&db, project, vec![n1]);

    let wrong_this: TdObjEnum = make_number_obj(&db, 1.0_f64.to_bits()).into();
    let result = NativeFuncKind::NodeSetFilter.resolve()(&db, project, Some(wrong_this), vec![]);
    assert!(result.is_err());

    let result = NativeFuncKind::NodeSetFilter.resolve()(&db, project, Some(node_set), vec![]);
    assert!(result.is_err());
  }

  /* follow on missing field */

  // follow on nodes without the requested field returns an empty node set
  #[test]
  fn node_set_follow_should_return_empty_set_for_unknown_field() {
    let (db, project) = make_db();
    let n1: TdObjEnum = make_number_obj(&db, 1.0_f64.to_bits()).into();
    let node_set = make_node_set(&db, project, vec![n1]);
    let field_arg: TdObjEnum =
      super::super::string::TdStringObj::new(&db, IStr::new("nonexistent")).into();

    let follow_result =
      NativeFuncKind::NodeSetFollow.resolve()(&db, project, Some(node_set), vec![field_arg]);
    assert!(follow_result.is_ok());

    let count_result =
      NativeFuncKind::NodeSetCount.resolve()(&db, project, Some(follow_result.unwrap()), vec![]);
    assert_eq!(count_result.unwrap().to_display_string(&db), "0");
  }
}
