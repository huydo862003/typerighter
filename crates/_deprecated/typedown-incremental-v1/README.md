# typedown-incremental (v1 - deprecated)

This is the original incremental computation engine. Replaced by `typedown-incremental` (v2).

## Macro API

### `#[query_db]`

Marks a struct as the database. Must have a `storage: QueryStorage` field.

```rust
#[query_db]
pub struct Database {
  pub storage: QueryStorage,
}
```

Generates:
- `impl QueryDatabase for Database` with `storage()` / `storage_mut()` accessors
- `impl SerializableQueryDatabase for Database`

### `#[query_input]`

Defines an input struct whose fields are externally set and trigger recomputation when changed. Fields must be `Send + Sync + Clone`.

```rust
#[query_input]
pub struct RangeConfig {
  count: usize,
}
```

Generates:
- A newtype wrapper around `u32` (the input id)
- `RangeConfig::new(db, count) -> RangeConfig` - creates a new input
- `input.count(db) -> usize` - getter per field (clones the value)
- `input.set_count(db, value)` - setter per field (triggers recomputation)
- `RangeConfig::iter(db)` - iterates all input entries

### `#[query_interned]`

Defines an interned struct. Equal field values map to the same id (deduplication). Fields must be `Send + Sync + Clone + Hash + Eq`.

```rust
#[query_interned]
pub struct FibInput {
  n: usize,
}
```

Can include a `'db` lifetime if fields reference other derived/interned types:

```rust
#[query_interned]
pub struct Pair<'db> {
  a: IdResult<'db>,
  b: IdResult<'db>,
}
```

Generates:
- A newtype wrapper around `u32`
- `FibInput::new(db, n) -> FibInput` - interns the value (returns existing id if equal)
- `input.n(db) -> usize` - getter per field

### `#[query_derived]` on structs

Defines a derived struct whose fields are computed and cached. Must have a `'db` lifetime. Fields must be `Send + Sync + Clone`.

```rust
#[query_derived]
pub struct FibResult<'db> {
  #[id]
  n: usize,
  value: usize,
}
```

- `#[id]` marks fields used for identity hashing (stable identity across revisions)
- `#[return_ref]` on a field makes the getter return `&'db T` instead of cloning

Generates:
- A newtype wrapper around `u32` with `PhantomData<&'db dyn QueryDatabase>`
- `FibResult::new(db, n, value) -> FibResult<'db>` - creates or updates by identity
- `result.n(db) -> usize` - getter per field (clones by default)
- `result.value(db) -> usize` - getter per field
- `result.try_n(db) -> Option<usize>` - fallible getter for serialization paths

### `#[query_derived]` on functions

Defines a derived query function. Must take `&'db Database` as first argument. The return value is cached and recomputed only when dependencies change.

```rust
#[query_derived]
pub fn fibonacci<'db>(db: &'db Database, input: FibInput) -> FibResult<'db> {
  let n = input.n(db);
  if n <= 1 {
    return FibResult::new(db, n, n);
  }
  let a = FibInput::new(db, n - 1);
  let b = FibInput::new(db, n - 2);
  FibResult::new(db, n, fibonacci(db, a).value(db) + fibonacci(db, b).value(db))
}
```

Generates:
- A marker struct with the function name
- A public function with the same signature that checks the cache before executing
- Automatic dependency tracking (reads to inputs/derived fields are recorded)

### Modifiers

Pass modifiers in the attribute:

```rust
#[query_derived(no_hash)]      // skip fingerprinting for this ingredient
#[query_derived(custom_hash)]  // skip auto-generated StableHash impl (you provide your own)
```

## Derive macros

```rust
#[derive(Encodable)]     // binary serialization for cache persistence
#[derive(Decodable)]     // binary deserialization for cache persistence
#[derive(StableHash)]    // deterministic hashing across compilations
#[derive(StableCompare)] // deterministic ordering across compilations
```

## Example: fibonacci with caching

```rust
use typedown_incremental_macros::{query_db, query_derived, query_interned};
use typedown_incremental::{QueryDatabase, QueryStorage};

#[query_db]
pub struct Database {
  pub storage: QueryStorage,
}

#[query_interned]
pub struct FibInput {
  n: usize,
}

#[query_derived]
pub struct FibResult<'db> {
  #[id]
  n: usize,
  value: usize,
}

#[query_derived]
pub fn fibonacci<'db>(db: &'db Database, input: FibInput) -> FibResult<'db> {
  let n = input.n(db);
  if n <= 1 {
    return FibResult::new(db, n, n);
  }
  let a = FibInput::new(db, n - 1);
  let b = FibInput::new(db, n - 2);
  FibResult::new(db, n, fibonacci(db, a).value(db) + fibonacci(db, b).value(db))
}
```

## Technical debts

I intended to clean these up but we're deprecating this anyways :P

- In QueryStorage, the fingerprint cache for inputs and derived values live in 2 different places, but they are tightly coupled: when input/derived values change or are moved, the fingerprint cache also needs to be updated. It makes more sense to couple them in one abstraction to avoid forgetting to update one when the other changes.
