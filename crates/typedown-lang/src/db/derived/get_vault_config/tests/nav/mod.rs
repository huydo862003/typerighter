use crate::db::derived::get_vault_config::get_vault_config;
use crate::tests::utils::fixture::load_local_vault;

/* nav */

#[test]
fn extracts_nav_items() {
  let (db, project, _) = load_local_vault(file!(), "../fixtures/nav_vault", "page.td");
  let config = get_vault_config(&db, project).get();
  let nav = &config.value(&db).nav_items;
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
  let (db, project, _) = load_local_vault(file!(), "fixture", "valid_person.td");
  let config = get_vault_config(&db, project).get();
  assert!(config.value(&db).nav_items.is_empty());
}
