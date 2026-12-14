use super::utils::*;

#[test]
fn green_check_should_skip_recomputation_when_dependencies_unchanged() {
  let mut db = make_db();
  let config = VersionConfig::new(&mut db, 1);
  versioned_result(&db, config).get();

  let other = RangeConfig::new(&mut db, 10);
  other.value_mut(&mut db).count = 11;

  take_log();
  assert_eq!(versioned_result(&db, config).get(), 1);
  assert!(take_log().is_empty());
}

#[test]
fn backdating_should_keep_downstream_cached_when_upstream_value_is_unchanged() {
  let mut db = make_db();
  let config = VersionConfig::new(&mut db, 1);
  downstream_of_parity(&db, config).get();

  config.value_mut(&mut db).version = 3;

  take_log();
  assert_eq!(downstream_of_parity(&db, config).get(), 1001);
  assert_eq!(take_log(), vec!["executing parity_of_version"]);
}

#[test]
fn backdating_should_reexecute_downstream_when_upstream_value_changes() {
  let mut db = make_db();
  let config = VersionConfig::new(&mut db, 1);
  downstream_of_versioned(&db, config).get();

  config.value_mut(&mut db).version = 2;

  take_log();
  assert_eq!(downstream_of_versioned(&db, config).get(), 1002);
  assert_eq!(
    take_log(),
    vec![
      "executing versioned_result",
      "executing downstream_of_versioned"
    ]
  );
}

#[test]
fn backdating_should_keep_downstream_cached_across_multiple_unrelated_bumps() {
  let mut db = make_db();
  let config = VersionConfig::new(&mut db, 5);
  downstream_of_versioned(&db, config).get();

  let other = RangeConfig::new(&mut db, 1);
  for count in 2..=5 {
    other.value_mut(&mut db).count = count;
  }

  take_log();
  downstream_of_versioned(&db, config).get();
  assert!(take_log().is_empty());
}

#[test]
fn backdating_should_execute_downstream_once_per_revision_after_upstream_change() {
  let mut db = make_db();
  let config = VersionConfig::new(&mut db, 1);
  downstream_of_versioned(&db, config).get();

  config.value_mut(&mut db).version = 3;

  take_log();
  downstream_of_versioned(&db, config).get();
  downstream_of_versioned(&db, config).get();
  let executions = take_log()
    .iter()
    .filter(|entry| *entry == "executing downstream_of_versioned")
    .count();
  assert_eq!(executions, 1);
}
