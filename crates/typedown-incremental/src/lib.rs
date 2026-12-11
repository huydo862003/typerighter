extern crate self as typedown_incremental;

mod core;
mod db;
mod dependency;
mod ingredients;
mod jar;
mod storage;
#[cfg(test)]
mod tests;

#[doc(hidden)]
pub use core::SegPool;
#[doc(hidden)]
pub use core::TaggedIndex;
pub use db::QueryDatabase;
#[doc(hidden)]
pub use dependency::DependencyId;
pub use ingredients::{DerivedIngredient, InputIngredient, InternedIngredient, QueryIngredient};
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
pub use storage::Cancelled;
pub use storage::QueryCycle;
pub use storage::QueryExecutionGuard;
pub use storage::QueryStorage;
pub use storage::Revision;
pub use storage::catch_cancelled;
pub use typedown_incremental_macros::{query_db, query_derived, query_input, query_interned};
// Re-exported so macro expansions do not require these as direct dependencies of user crates
#[doc(hidden)]
pub use inventory;
#[doc(hidden)]
pub use rayon;
