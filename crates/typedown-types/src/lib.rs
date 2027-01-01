//! Shared utilities for the typedown ecosystem

mod collections;
pub use collections::{BuildHasher, DashMap, HashMap, HashSet, Hasher, mapref};
pub mod either;
pub mod file_stream;
pub mod istr;
mod istr_constants;
pub mod path;
pub mod scratch_arena;
pub mod stream;
pub mod string;
pub mod string_stream;
pub mod text_range;
pub mod unescape;
