use super::utils::*;

#[test]
fn input_should_return_initial_values() {
  let mut db = make_db();
  let settings = Settings::new(&mut db, 42, "hello".to_string());
  assert_eq!(settings.value(&db).count, 42);
  assert_eq!(settings.value(&db).label, "hello");
}

#[test]
fn input_should_reflect_updated_field_values() {
  let mut db = make_db();
  let settings = Settings::new(&mut db, 1, "v1".to_string());
  {
    let value = settings.value_mut(&mut db);
    value.count = 99;
    value.label = "v2".to_string();
  }
  assert_eq!(settings.value(&db).count, 99);
  assert_eq!(settings.value(&db).label, "v2");
}

#[test]
fn input_creation_should_not_bump_revision() {
  let mut db = make_db();
  let revision_before = db.storage.revision();
  Settings::new(&mut db, 1, "a".to_string());
  assert_eq!(db.storage.revision(), revision_before);
}

#[test]
fn input_mutation_should_bump_revision() {
  let mut db = make_db();
  let settings = Settings::new(&mut db, 1, "a".to_string());
  let revision_before = db.storage.revision();
  settings.value_mut(&mut db).count = 2;
  assert!(db.storage.revision() > revision_before);
}
