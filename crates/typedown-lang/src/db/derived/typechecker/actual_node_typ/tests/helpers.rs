pub(super) use super::super::{actual_node_typ, generalize_free_variables};

use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::get_obj_typ;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{
  Binder, File, LazyTyp, LitValue, Project, ProjectRedNode, TdBoundVariableTyp, TdFreeVariableTyp,
  TdTypEnum, TypResult, Variance,
};
use std::collections::HashMap;
use std::path::PathBuf;

pub(super) fn is_lit_string(db: &TypedownDatabase, typ: &TdTypEnum, expected: &str) -> bool {
  if let TdTypEnum::TdLitTyp(lit) = typ {
    return lit.value(db) == LitValue::String(expected.to_string());
  }
  false
}

pub(super) fn is_lit_number(db: &TypedownDatabase, typ: &TdTypEnum, expected: &str) -> bool {
  if let TdTypEnum::TdLitTyp(lit) = typ {
    return lit.value(db) == LitValue::Number(expected.to_string());
  }
  false
}

pub(super) fn is_lit_bool(db: &TypedownDatabase, typ: &TdTypEnum<'_>, expected: bool) -> bool {
  if let TdTypEnum::TdLitTyp(lit) = typ {
    return lit.value(db) == LitValue::Bool(expected);
  }
  false
}

pub(super) fn vault_root() -> PathBuf {
  PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/evaluate_schema/my_vault")
}

// generalize_free_variables tests

pub(super) fn create_test_mapping<'db>(
  db: &'db TypedownDatabase,
  site: ProjectRedNode,
  count: usize,
) -> (
  Vec<TdFreeVariableTyp<'db>>,
  Vec<TdBoundVariableTyp<'db>>,
  HashMap<TdFreeVariableTyp<'db>, TdBoundVariableTyp<'db>>,
) {
  let mut free_variables = vec![];
  let mut bound_variables = vec![];
  let mut mapping = HashMap::new();
  for index in 0..count {
    let bound = TdBoundVariableTyp::new(
      db,
      Binder::Closure(site.clone()),
      index,
      LazyTyp::eager(get_obj_typ(db).into()),
      Variance::Covariant,
    );
    let free = TdFreeVariableTyp::new(db, bound, site.clone());
    mapping.insert(free, bound);
    free_variables.push(free);
    bound_variables.push(bound);
  }
  (free_variables, bound_variables, mapping)
}

/* vault.from_nodes type inference */

pub(super) fn get_result_typ<'a>(
  db: &'a TypedownDatabase,
  project: Project,
  file: File,
) -> TypResult<'a> {
  let root_node = parse_file(db, project, file).ast(db);
  let entries = root_node.mapping_entries().expect("should have entries");
  let result_node = entries
    .into_iter()
    .find(|(key, _)| key == "result")
    .map(|(_, value)| value)
    .expect("should have result field");
  actual_node_typ(db, result_node)
}
