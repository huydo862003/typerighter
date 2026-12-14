use super::utils::*;

#[test]
fn interned_should_deduplicate_equal_values() {
  let db = make_db();
  let first = Symbol::new(&db, "alpha".to_string());
  let second = Symbol::new(&db, "alpha".to_string());
  assert_eq!(first, second);
}

#[test]
fn interned_should_distinguish_different_values() {
  let db = make_db();
  let first = Symbol::new(&db, "alpha".to_string());
  let second = Symbol::new(&db, "beta".to_string());
  assert_ne!(first, second);
  assert_eq!(first.value(&db).name, "alpha");
  assert_eq!(second.value(&db).name, "beta");
}
