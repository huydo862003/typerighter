use std::hash::Hash;

use strum::FromRepr;
use typedown_incremental::query_interned;
use typedown_types::istr::IStr;

use super::{TdBoundVariableTyp, TdTypEnum};
use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_typ::evaluate_typ_unvalidated;
use crate::db::types::Symbol;
use crate::db::types::typecheck::substitute_variables;

#[query_interned(TypedownDatabase)]
pub struct FuncSignature<'db> {
  pub typ_params: Option<TypParams<'db>>,
  pub params: Vec<LazyTyp<'db>>,
  pub ret: LazyTyp<'db>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromRepr)]
#[repr(u8)]
#[derive(Default)]
pub enum Variance {
  #[default]
  Covariant = 0,
  Contravariant = 1,
  Invariant = 2,
}

#[query_interned(TypedownDatabase)]
pub struct TypParams<'db> {
  pub params: Vec<TdBoundVariableTyp<'db>>,
  pub bindings: Vec<LazyTyp<'db>>,
}

impl<'db> TypParams<'db> {
  pub fn instantiate(
    &self,
    db: &'db TypedownDatabase,
    args: Vec<LazyTyp<'db>>,
  ) -> Option<TypParams<'db>> {
    let params = self.value(db).params.clone();
    if params.len() != args.len() {
      return None;
    }
    Some(TypParams::new(db, params, args))
  }

  pub fn bind(
    &self,
    db: &'db TypedownDatabase,
    index: usize,
    arg: LazyTyp<'db>,
  ) -> Option<TypParams<'db>> {
    let params = self.value(db).params.clone();
    let mut bindings = self.value(db).bindings.clone();
    if index >= params.len() {
      return None;
    }
    if bindings.len() <= index {
      bindings.resize(index + 1, arg.clone());
    }
    bindings[index] = arg;
    Some(TypParams::new(db, params, bindings))
  }

  pub fn get_param(
    &self,
    db: &'db TypedownDatabase,
    index: usize,
  ) -> Option<TdBoundVariableTyp<'db>> {
    self.value(db).params.get(index).copied()
  }

  pub fn get_binding(&self, db: &'db TypedownDatabase, index: usize) -> Option<LazyTyp<'db>> {
    self.value(db).bindings.get(index).cloned()
  }

  pub fn get_by_index(
    &self,
    db: &'db TypedownDatabase,
    index: usize,
  ) -> Option<TdBoundVariableTyp<'db>> {
    self.value(db).params.get(index).copied()
  }

  pub fn is_instantiated(&self, db: &TypedownDatabase) -> bool {
    let params = self.value(db).params.clone();
    let bindings = self.value(db).bindings.clone();
    !params.is_empty() && params.len() == bindings.len()
  }

  pub fn arity(&self, db: &TypedownDatabase) -> usize {
    let params = self.value(db).params.len();
    let bound = self.value(db).bindings.len();
    params.saturating_sub(bound)
  }

  pub fn len(&self, db: &TypedownDatabase) -> usize {
    self.value(db).params.len()
  }

  pub fn is_empty(&self, db: &TypedownDatabase) -> bool {
    self.value(db).params.is_empty()
  }
}

// A type reference that may be eagerly resolved or lazily deferred to a symbol with optional pending substitution bindings
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LazyTyp<'db> {
  Eager(TdTypEnum<'db>),
  Lazy(Symbol, Vec<(TdBoundVariableTyp<'db>, LazyTyp<'db>)>),
}

impl<'db> LazyTyp<'db> {
  pub fn eager(typ: TdTypEnum<'db>) -> Self {
    LazyTyp::Eager(typ)
  }

  pub fn lazy(symbol: Symbol) -> Self {
    LazyTyp::Lazy(symbol, vec![])
  }

  pub fn resolve(&self, db: &'db TypedownDatabase) -> Option<TdTypEnum<'db>> {
    match self {
      LazyTyp::Eager(typ) => Some(typ.clone()),
      LazyTyp::Lazy(symbol, bindings) => {
        let base = evaluate_typ_unvalidated(db, *symbol)
          .value(db)
          .typ
          .clone()?;
        if bindings.is_empty() {
          return Some(base);
        }
        let binding_map: typedown_types::HashMap<TdBoundVariableTyp<'db>, LazyTyp<'db>> =
          bindings.iter().cloned().collect();
        Some(substitute_variables(db, &base, &binding_map))
      }
    }
  }

  pub fn as_eager(&self) -> Option<TdTypEnum<'db>> {
    match self {
      LazyTyp::Eager(typ) => Some(typ.clone()),
      _ => None,
    }
  }
}

/// A concrete literal value used in literal constraints
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LitValue<'db> {
  String(IStr),
  Bool(bool),
  // f64 cannot be hashed so we store in IStr
  Number(IStr),
  Typ(TdTypEnum<'db>),
}
