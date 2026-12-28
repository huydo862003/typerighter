use typedown_types::istr::IStr;

use crate::db::TypedownDatabase;
use crate::db::types::{LitValue, TdTypEnum};

use super::super::TdStaticTyp;

// Projection<T, K>: look up field K on type T
// K must be lit<"field_name"> for resolution
// If T is a variable, best-effort reduction using upper bound
pub fn resolve_projection<'db>(
  db: &'db TypedownDatabase,
  object_typ: &TdTypEnum<'db>,
  key_typ: &TdTypEnum<'db>,
) -> Option<TdTypEnum<'db>> {
  let key = match key_typ {
    TdTypEnum::TdLitTyp(lit) => match &lit.value(db).value {
      LitValue::String(string) => IStr::new(string),
      _ => return None,
    },
    _ => return None,
  };

  // Try direct lookup first
  if let Some(result) = object_typ.lookup_field_typ(db, key.as_str()) {
    return Some(result);
  }

  // Best-effort: if object is a variable, try its upper bound
  match object_typ {
    TdTypEnum::TdBoundVariableTyp(bound) => (*bound)
      .value(db)
      .upper_bound
      .resolve(db)?
      .lookup_field_typ(db, key.as_str()),
    TdTypEnum::TdFreeVariableTyp(free) => (*free)
      .value(db)
      .bound_origin
      .value(db)
      .upper_bound
      .resolve(db)?
      .lookup_field_typ(db, key.as_str()),
    _ => None,
  }
}
