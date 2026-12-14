use crate::db::derived::get_vault_config::get_vault_config;
use crate::tests::utils::fixture::load_local_vault;

/* repo */

#[test]
fn repo_string_shorthand() {
  let (db, project, _) = load_local_vault(file!(), "../fixtures/repo_string_vault", "page.td");
  let config = get_vault_config(&db, project).get();
  assert_eq!(
    config.value(&db).repo_url.as_deref(),
    Some("https://github.com/example/repo")
  );
  assert_eq!(config.value(&db).repo_root.as_ref(), None);
}

#[test]
fn repo_object_form() {
  let (db, project, _) = load_local_vault(file!(), "../fixtures/repo_vault", "page.td");
  let config = get_vault_config(&db, project).get();
  assert_eq!(
    config.value(&db).repo_url.as_deref(),
    Some("https://github.com/example/repo")
  );
  assert_eq!(config.value(&db).repo_root.as_deref(), Some("docs"));
}
