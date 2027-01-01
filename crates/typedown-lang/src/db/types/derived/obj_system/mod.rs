mod base;
mod blob;
mod bool;
mod bound_variable;
mod builtin_schemas;
mod computed_typ;
mod datetime;
mod dict;
mod existential;
mod func;
mod icon;
mod instance;
mod list;
mod literal;
mod math;
mod native_func;
mod never;
mod null;
mod number;
mod obj;
mod product;
mod schema;
mod string;
mod sum;
#[cfg(test)]
mod tests;
pub mod typecheck;
mod variable;

use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

use strum::FromRepr;

pub use base::*;
pub use blob::*;
pub use bool::*;
pub use bound_variable::*;
pub use builtin_schemas::node_set::*;
pub use builtin_schemas::vault::*;
pub use computed_typ::*;
pub use datetime::*;
pub use dict::*;
pub use existential::*;
pub use func::*;
pub use icon::*;
pub use instance::*;
pub use list::*;
pub use literal::*;
pub use math::*;
pub use native_func::*;
pub use never::*;
pub use null::*;
pub use number::*;
pub use obj::*;
pub use product::*;
pub use schema::*;
pub use string::*;
pub use sum::*;
pub use variable::*;

use ambassador::Delegate;
use derive_more::From;
use enum_as_inner::EnumAsInner;
use typedown_types::istr::IStr;

use crate::db::TypedownDatabase;
use crate::db::types::{FuncSignature, InstantiateResult, LazyTyp, TypParams};
use crate::syntax::diagnostic::TdDiagnostic;

use typedown_incremental::{DependencyId, QueryDependencyId};

/* All type variants in the system
 * Split into two categories:
 * 1. Runtime types: can be returned by TdRuntimeObj::get_typ(), the actual type of a value at runtime.
 * 2. Static-only types: exist only in type signatures and typechecking, never the type of a runtime value. */
#[derive(Debug, Clone, From, Delegate, EnumAsInner)]
#[delegate(TdRuntimeObj<'x>, generics = "'x")]
#[delegate(TdStaticTyp<'x>, generics = "'x")]
pub enum TdTypEnum<'db> {
  /* Runtime types */
  TdTypTyp(TdTypTyp<'db>),
  TdBoolTyp(TdBoolTyp<'db>),
  TdStringTyp(TdStringTyp<'db>),
  TdNumberTyp(TdNumberTyp<'db>),
  TdMathTyp(TdMathTyp<'db>),
  TdFuncTyp(TdFuncTyp<'db>),
  TdListTyp(TdListTyp<'db>),
  TdDictTyp(TdDictTyp<'db>),
  TdDateTimeTyp(TdDateTimeTyp<'db>),
  TdDateTyp(TdDateTyp<'db>),
  TdTimeTyp(TdTimeTyp<'db>),
  TdProductTyp(TdProductTyp<'db>),
  TdSchemaMetaTyp(TdSchemaMetaTyp<'db>),
  TdSchemaTyp(TdSchemaTyp<'db>),
  TdBlobTyp(TdBlobTyp<'db>),
  TdNullTyp(TdNullTyp<'db>),
  TdObjTyp(TdObjTyp<'db>),
  TdIconTyp(TdIconTyp<'db>),
  /* Static-only types: exist as objects in the database for meta inspection, but get_typ() can only return runtime types */
  TdNeverTyp(TdNeverTyp<'db>),
  TdLitTyp(TdLitTyp<'db>),
  TdSumTyp(TdSumTyp<'db>),
  TdFreeVariableTyp(TdFreeVariableTyp<'db>),
  TdExistentialTyp(TdExistentialTyp<'db>),
  TdExistentialVariableTyp(TdExistentialVariableTyp<'db>),
  TdMetatypeInstanceTyp(TdMetatypeInstanceTyp<'db>),
  TdBoundVariableTyp(TdBoundVariableTyp<'db>),
  TdComputedTyp(TdComputedTyp<'db>),
}

// Use this instead of dyn
// The primitive object kinds are fixed anyways
#[derive(Debug, Clone, From, Delegate, EnumAsInner)]
#[delegate(TdRuntimeObj<'x>, generics = "'x")]
pub enum TdObjEnum<'db> {
  // Types are objects
  TdTypObj(TdTypEnum<'db>),
  // Objects
  TdBoolObj(TdBoolObj<'db>),
  TdStringObj(TdStringObj<'db>),
  TdNumberObj(TdNumberObj<'db>),
  TdMathObj(TdMathObj<'db>),
  TdFuncObj(TdFuncObj<'db>),
  TdListObj(TdListObj<'db>),
  TdDictObj(TdDictObj<'db>),
  TdDateTimeObj(TdDateTimeObj<'db>),
  TdDateObj(TdDateObj<'db>),
  TdTimeObj(TdTimeObj<'db>),
  TdProductObj(TdProductObj<'db>),
  TdSchemaObj(TdSchemaObj<'db>),
  TdBlobObj(TdBlobObj<'db>),
  TdNullObj(TdNullObj<'db>),
  TdVaultObj(TdVaultObj<'db>),
  TdIconObj(TdIconObj<'db>),
  TdNodeSetObj(TdNodeSetObj<'db>),
}

// Allow converting concrete type structs directly to TdObjectEnum via TdTypeEnum
macro_rules! impl_from_typ_for_obj_enum {
  ($($ty:ident),+ $(,)?) => {
    $(
      impl<'db> From<$ty<'db>> for TdObjEnum<'db> {
        fn from(value: $ty<'db>) -> Self {
          TdObjEnum::TdTypObj(TdTypEnum::from(value))
        }
      }
    )+
  };
}

impl_from_typ_for_obj_enum!(
  TdTypTyp,
  TdBoolTyp,
  TdStringTyp,
  TdNumberTyp,
  TdMathTyp,
  TdFuncTyp,
  TdListTyp,
  TdDictTyp,
  TdDateTimeTyp,
  TdDateTyp,
  TdTimeTyp,
  TdProductTyp,
  TdSchemaMetaTyp,
  TdSchemaTyp,
  TdBlobTyp,
  TdNullTyp,
  TdNeverTyp,
  TdLitTyp,
  TdSumTyp,
  TdFreeVariableTyp,
  TdExistentialTyp,
  TdExistentialVariableTyp,
  TdObjTyp,
  TdIconTyp,
  TdMetatypeInstanceTyp,
  TdBoundVariableTyp,
  TdComputedTyp,
);

impl TdTypEnum<'_> {
  #[inline]
  pub fn as_id(&self) -> DependencyId {
    match self {
      TdTypEnum::TdTypTyp(value) => value.as_id(),
      TdTypEnum::TdBoolTyp(value) => value.as_id(),
      TdTypEnum::TdStringTyp(value) => value.as_id(),
      TdTypEnum::TdNumberTyp(value) => value.as_id(),
      TdTypEnum::TdMathTyp(value) => value.as_id(),
      TdTypEnum::TdFuncTyp(value) => value.as_id(),
      TdTypEnum::TdListTyp(value) => value.as_id(),
      TdTypEnum::TdDictTyp(value) => value.as_id(),
      TdTypEnum::TdDateTimeTyp(value) => value.as_id(),
      TdTypEnum::TdDateTyp(value) => value.as_id(),
      TdTypEnum::TdTimeTyp(value) => value.as_id(),
      TdTypEnum::TdProductTyp(value) => value.as_id(),
      TdTypEnum::TdSchemaMetaTyp(value) => value.as_id(),
      TdTypEnum::TdSchemaTyp(value) => value.as_id(),
      TdTypEnum::TdBlobTyp(value) => value.as_id(),
      TdTypEnum::TdNullTyp(value) => value.as_id(),
      TdTypEnum::TdNeverTyp(value) => value.as_id(),
      TdTypEnum::TdLitTyp(value) => value.as_id(),
      TdTypEnum::TdSumTyp(value) => value.as_id(),
      TdTypEnum::TdFreeVariableTyp(value) => value.as_id(),
      TdTypEnum::TdExistentialTyp(value) => value.as_id(),
      TdTypEnum::TdExistentialVariableTyp(value) => value.as_id(),
      TdTypEnum::TdObjTyp(value) => value.as_id(),
      TdTypEnum::TdIconTyp(value) => value.as_id(),
      TdTypEnum::TdMetatypeInstanceTyp(value) => value.as_id(),
      TdTypEnum::TdBoundVariableTyp(value) => value.as_id(),
      TdTypEnum::TdComputedTyp(value) => value.as_id(),
    }
  }
}

impl TdObjEnum<'_> {
  #[inline]
  pub fn as_id(&self) -> DependencyId {
    match self {
      TdObjEnum::TdTypObj(value) => value.as_id(),
      TdObjEnum::TdBoolObj(value) => value.as_id(),
      TdObjEnum::TdStringObj(value) => value.as_id(),
      TdObjEnum::TdNumberObj(value) => value.as_id(),
      TdObjEnum::TdMathObj(value) => value.as_id(),
      TdObjEnum::TdFuncObj(value) => value.as_id(),
      TdObjEnum::TdListObj(value) => value.as_id(),
      TdObjEnum::TdDictObj(value) => value.as_id(),
      TdObjEnum::TdDateTimeObj(value) => value.as_id(),
      TdObjEnum::TdDateObj(value) => value.as_id(),
      TdObjEnum::TdTimeObj(value) => value.as_id(),
      TdObjEnum::TdProductObj(value) => value.as_id(),
      TdObjEnum::TdSchemaObj(value) => value.as_id(),
      TdObjEnum::TdBlobObj(value) => value.as_id(),
      TdObjEnum::TdNullObj(value) => value.as_id(),
      TdObjEnum::TdVaultObj(value) => value.as_id(),
      TdObjEnum::TdIconObj(value) => value.as_id(),
      TdObjEnum::TdNodeSetObj(value) => value.as_id(),
    }
  }
}

impl QueryDependencyId for TdTypEnum<'_> {
  #[inline]
  fn as_id(&self) -> DependencyId {
    TdTypEnum::as_id(self)
  }
}

impl QueryDependencyId for TdObjEnum<'_> {
  #[inline]
  fn as_id(&self) -> DependencyId {
    TdObjEnum::as_id(self)
  }
}

impl PartialEq for TdTypEnum<'_> {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.as_id() == other.as_id()
  }
}
impl Eq for TdTypEnum<'_> {}

impl Hash for TdTypEnum<'_> {
  #[inline]
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.as_id().hash(state);
  }
}

impl PartialEq for TdObjEnum<'_> {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.as_id() == other.as_id()
  }
}
impl Eq for TdObjEnum<'_> {}

impl Hash for TdObjEnum<'_> {
  #[inline]
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.as_id().hash(state);
  }
}

#[derive(FromRepr)]
#[repr(u8)]
pub enum TdTypeKind {
  Typ = 0,
  Obj = 1,
  String = 2,
  Bool = 3,
  Number = 4,
  Math = 5,
  List = 6,
  Dict = 7,
  Func = 8,
  Product = 9,
  DateTime = 10,
  Date = 11,
  Time = 12,
  Blob = 13,
  Null = 14,
  Never = 15,
  Lit = 16,
  Sum = 17,
  SchemaMetaTyp = 18,
  Schema = 19,
  Existential = 20,
  Variable = 21,
  Icon = 22,
  MetatypeInstance = 23,
  BoundVariable = 24,
  ExistentialVariable = 25,
  Computed = 26,
}

#[derive(FromRepr)]
#[repr(u8)]
pub enum TdObjectKind {
  // Types (wraps TdTypeEnum)
  Typ = 0,
  // Object-only
  StringObj = 128,
  BoolObj = 129,
  NumObj = 130,
  MathObj = 131,
  ListObj = 132,
  DictObj = 133,
  FuncObj = 134,
  ProductObj = 135,
  DateTimeObj = 136,
  DateObj = 137,
  TimeObj = 138,
  BlobObj = 139,
  VaultObj = 140,
  NullObj = 141,
  SchemaObj = 142,
  IconObj = 143,
  NodeSetObj = 144,
}
