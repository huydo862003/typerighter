use super::utils::*;

#[test]
fn query_should_recompute_when_input_changes() {
  let mut db = make_db();
  let config = VersionConfig::new(&mut db, 1);
  assert_eq!(versioned_result(&db, config).get(), 1);

  config.value_mut(&mut db).version = 2;

  take_log();
  assert_eq!(versioned_result(&db, config).get(), 2);
  assert_eq!(take_log(), vec!["executing versioned_result"]);
}

#[test]
fn query_should_compute_new_keys_while_reusing_cached_subqueries() {
  let db = make_db();
  fib(&db, 3).get();

  take_log();
  assert_eq!(fib(&db, 4).get(), 3);
  assert_eq!(take_log(), vec!["computing fib(4).get()"]);
}

#[test]
fn query_should_cache_independently_per_input_handle() {
  let mut db = make_db();
  let first = VersionConfig::new(&mut db, 1);
  let second = VersionConfig::new(&mut db, 2);

  assert_eq!(versioned_result(&db, first).get(), 1);
  assert_eq!(versioned_result(&db, second).get(), 2);

  first.value_mut(&mut db).version = 10;
  assert_eq!(versioned_result(&db, first).get(), 10);
  assert_eq!(versioned_result(&db, second).get(), 2);
}
