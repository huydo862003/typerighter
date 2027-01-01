//! Fast non-cryptographic collection type aliases backed by `rustc-hash`.

pub type HashMap<K, V> = rustc_hash::FxHashMap<K, V>;
pub type HashSet<T> = rustc_hash::FxHashSet<T>;
pub use dashmap::mapref;
pub type DashMap<K, V> = dashmap::DashMap<K, V, rustc_hash::FxBuildHasher>;
pub type Hasher = rustc_hash::FxHasher;
pub type BuildHasher = rustc_hash::FxBuildHasher;
