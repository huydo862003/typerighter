use crate::db::derived::get_vault_config::get_vault_config;
use crate::tests::utils::fixture::{load_vault_fixture, load_vault_fixture_at};

/* nav */

#[test]
fn extracts_nav_items() {
  let (db, project, _) = load_vault_fixture_at(
    "src/db/derived/get_vault_config/tests/fixtures/nav_vault",
    "page.td",
  );
  let config = get_vault_config(&db, project);
  let nav = config.value(&db).nav_items.clone();
  // Items with empty text or missing text are skipped
  assert_eq!(nav.len(), 2);
  // Item with icon
  assert_eq!(nav[0].0, "Guide");
  assert_eq!(nav[0].1, "/guide");
  assert_eq!(nav[0].2, Some("book-open".to_string()));
  // Item without icon
  assert_eq!(nav[1].0, "GitHub");
  assert_eq!(nav[1].1, "https://github.com/example");
  assert_eq!(nav[1].2, None);
}

#[test]
fn empty_nav_when_not_configured() {
  let (db, project, _) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let config = get_vault_config(&db, project);
  assert!(config.value(&db).nav_items.clone().is_empty());
}
