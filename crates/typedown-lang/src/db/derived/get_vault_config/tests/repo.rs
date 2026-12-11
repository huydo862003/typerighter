use crate::db::derived::get_vault_config::get_vault_config;
use crate::tests::utils::fixture::load_vault_fixture_at;

/* repo */

#[test]
fn repo_string_shorthand() {
  let (db, project, _) = load_vault_fixture_at(
    "src/db/derived/get_vault_config/tests/fixtures/repo_string_vault",
    "page.td",
  );
  let config = get_vault_config(&db, project);
  assert_eq!(
    config.value(&db).repo_url.clone().as_deref(),
    Some("https://github.com/example/repo")
  );
  assert_eq!(config.value(&db).repo_root.clone().as_ref(), None);
}

#[test]
fn repo_object_form() {
  let (db, project, _) = load_vault_fixture_at(
    "src/db/derived/get_vault_config/tests/fixtures/repo_vault",
    "page.td",
  );
  let config = get_vault_config(&db, project);
  assert_eq!(
    config.value(&db).repo_url.clone().as_deref(),
    Some("https://github.com/example/repo")
  );
  assert_eq!(config.value(&db).repo_root.clone().as_deref(), Some("docs"));
}
