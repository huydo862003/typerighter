use super::utils::*;

#[test]
fn query_should_return_base_cases() {
  let db = make_db();
  assert_eq!(fib(&db, 0), 0);
  assert_eq!(fib(&db, 1), 1);
}

#[test]
fn query_should_compute_recursive_result() {
  let db = make_db();
  assert_eq!(fib(&db, 10), 55);
}

#[test]
fn query_should_not_bump_revision_on_execution() {
  let db = make_db();
  let revision_before = db.storage.revision();
  fib(&db, 10);
  assert_eq!(db.storage.revision(), revision_before);
}

#[test]
fn query_should_memoize_subqueries_and_skip_rerun() {
  let db = make_db();
  take_log();

  assert_eq!(fib(&db, 5), 5);
  assert_eq!(
    take_log(),
    vec![
      "computing fib(5)",
      "computing fib(4)",
      "computing fib(3)",
      "computing fib(2)",
      "computing fib(1)",
      "computing fib(0)",
    ]
  );

  assert_eq!(fib(&db, 5), 5);
  assert!(take_log().is_empty());
}
