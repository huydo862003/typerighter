use crate::integrations::export::frontmatter::export_ssg_flags;
use crate::tests::utils::fixture::load_vault_fixture;

/* SSG flag extraction */

// File with _ssg.show_in_sidebar: false is hidden from sidebar
#[test]
fn export_hidden_from_sidebar_when_ssg_flag_set_should_be_false() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "hidden_from_sidebar.td");
  let flags = export_ssg_flags(&db, project, file);
  assert!(
    !flags.show_in_sidebar,
    "file with _ssg.show_in_sidebar: false should be hidden"
  );
}

// File without _ssg field uses all-true defaults
#[test]
fn export_ssg_defaults_when_no_ssg_field_should_all_be_true() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let flags = export_ssg_flags(&db, project, file);
  assert!(
    flags.show_in_sidebar,
    "show_in_sidebar should default to true"
  );
  assert!(
    flags.show_in_search,
    "show_in_search should default to true"
  );
  assert!(flags.crawlable, "crawlable should default to true");
}

// _ssg.show_in_search: false only disables search
#[test]
fn export_ssg_show_in_search_false_should_only_affect_search() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "ssg_no_search.td");
  let flags = export_ssg_flags(&db, project, file);
  assert!(
    flags.show_in_sidebar,
    "show_in_sidebar should still be true"
  );
  assert!(!flags.show_in_search, "show_in_search should be false");
  assert!(flags.crawlable, "crawlable should still be true");
}

// _ssg.crawlable: false only disables crawling
#[test]
fn export_ssg_crawlable_false_should_only_affect_crawlable() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "ssg_not_crawlable.td");
  let flags = export_ssg_flags(&db, project, file);
  assert!(
    flags.show_in_sidebar,
    "show_in_sidebar should still be true"
  );
  assert!(flags.show_in_search, "show_in_search should still be true");
  assert!(!flags.crawlable, "crawlable should be false");
}
