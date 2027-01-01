extern crate self as typedown_incremental;

mod core;
mod db;
mod dependency;
mod ingredients;
mod jar;
mod query_call_handle;
mod storage;

#[cfg(test)]
mod tests;

pub use query_call_handle::QueryHandle;

#[doc(hidden)]
pub use core::SegPool;
#[doc(hidden)]
pub use core::TaggedIndex;
pub use db::QueryDatabase;
#[doc(hidden)]
pub use dependency::DependencyId;
pub use dependency::QueryDependencyId;
pub use ingredients::{DerivedIngredient, InputIngredient, InternedIngredient, QueryIngredient};
#[doc(hidden)]
pub use inventory;
#[doc(hidden)]
pub use jar::DerivedJar;
#[doc(hidden)]
pub use jar::InputJar;
#[doc(hidden)]
pub use jar::InternedJar;
#[doc(hidden)]
pub use jar::JAR_OFFSET_UNINIT;
#[doc(hidden)]
pub use jar::JarDescriptor;
#[doc(hidden)]
pub use jar::QueryJar;
#[doc(hidden)]
pub use jar::QueryJarEntryLookup;
#[doc(hidden)]
#[doc(hidden)]
pub use storage::Cancelled;
pub use storage::QueryCycle;
pub use storage::QueryExecutionGuard;
pub use storage::QueryStorage;
pub use storage::Revision;
pub mod tasks;

pub use tasks::init_task_pool;
pub use typedown_incremental_macros::{
  query_db, query_derived, query_input, query_interned, task_thread_local,
};
