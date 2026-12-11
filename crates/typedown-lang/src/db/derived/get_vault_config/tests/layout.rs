use crate::db::derived::get_vault_config::get_vault_config;
use crate::tests::utils::fixture::load_vault_fixture_at;

/* layout */

#[test]
fn layout_string_form() {
  let (db, project, _) = load_vault_fixture_at(
    "src/db/derived/get_vault_config/tests/fixtures/layout_string_vault",
    "page.td",
  );
  let config = get_vault_config(&db, project);
  assert_eq!(
    config
      .value(&db)
      .layout
      .clone()
      .unwrap()
      .component
      .as_deref(),
    Some("./theme/MyLayout.vue")
  );
  assert!(config.value(&db).layout.clone().unwrap().slots.is_empty());
}

#[test]
fn layout_slots_form() {
  let (db, project, _) = load_vault_fixture_at(
    "src/db/derived/get_vault_config/tests/fixtures/layout_slots_vault",
    "page.td",
  );
  let config = get_vault_config(&db, project);
  let binding = config.value(&db).layout.clone();
  let layout = binding.as_ref().expect("layout should be Some");
  assert!(layout.component.is_none());
  let slots = &layout.slots;
  assert_eq!(slots.len(), 2);
  assert_eq!(
    slots.get("layout_top"),
    Some(&"AnnouncementBar".to_string())
  );
  assert_eq!(slots.get("doc_after"), Some(&"CommentSection".to_string()));
}

#[test]
fn layout_not_found() {
  let (db, project, _) = load_vault_fixture_at(
    "src/db/derived/get_vault_config/tests/fixtures/layout_not_found_vault",
    "page.td",
  );
  let config = get_vault_config(&db, project);
  let binding = config.value(&db).layout.clone();
  let layout = binding.as_ref().expect("layout should be Some");
  assert_eq!(layout.component.as_deref(), Some("./theme/MyLayout.vue"));
  assert_eq!(layout.not_found.as_deref(), Some("./theme/NotFound.vue"));
  assert!(layout.slots.is_empty());
}
