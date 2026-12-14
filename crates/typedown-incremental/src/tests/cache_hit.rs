use super::utils::*;

#[test]
fn query_should_return_base_cases() {
  let db = make_db();
  assert_eq!(fib(&db, 0).get(), 0);
  assert_eq!(fib(&db, 1).get(), 1);
}

#[test]
fn query_should_compute_recursive_result() {
  let db = make_db();
  assert_eq!(fib(&db, 10).get(), 55);
}

#[test]
fn query_should_not_bump_revision_on_execution() {
  let db = make_db();
  let revision_before = db.storage.revision();
  fib(&db, 10).get();
  assert_eq!(db.storage.revision(), revision_before);
}

#[test]
fn query_should_memoize_subqueries_and_skip_rerun() {
  let db = make_db();
  take_log();

  assert_eq!(fib(&db, 5).get(), 5);
  assert_eq!(
    take_log(),
    vec![
      "computing fib(5).get()",
      "computing fib(4).get()",
      "computing fib(3).get()",
      "computing fib(2).get()",
      "computing fib(1).get()",
      "computing fib(0).get()",
    ]
  );

  assert_eq!(fib(&db, 5).get(), 5);
  assert!(take_log().is_empty());
}
