pub(super) use super::super::generalize_free_variables;
pub(super) use crate::tests::utils::typ::format_typ;
pub(super) use crate::tests::utils::typecheck::{
  infer_field_typ, infer_result_typ, infer_root_typ, infer_schema_root_typ,
};
use typedown_types::istr::IStr;

use crate::db::TypedownDatabase;
use crate::db::derived::get_builtin_typs::get_obj_typ;
use crate::db::types::{
  Binder, LazyTyp, ProjectRedNode, TdBoundVariableTyp, TdFreeVariableTyp, TdStaticTyp, TdTypEnum,
  Variance,
};
use typedown_types::HashMap;

// Create N free/bound variable pairs for generalize_free_variables tests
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
  let mut mapping = HashMap::default();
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

// Look up a field type on a resolved type (method/property access)
pub(super) fn get_typ_field_typ<'a>(
  db: &'a TypedownDatabase,
  typ: &TdTypEnum<'a>,
  field: &str,
) -> TdTypEnum<'a> {
  typ
    .lookup_field_typ(db, IStr::new(field))
    .unwrap_or_else(|| panic!("type should have field '{field}'"))
}
