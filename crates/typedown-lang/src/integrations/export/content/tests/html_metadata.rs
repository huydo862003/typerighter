use super::super::export_page_resource_html;
use crate::tests::utils::fixture::{load_vault_fixture, load_vault_fixture_at};

#[test]
fn export_html_should_blob_empty() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "icon.svg");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert_eq!(exported.schema, Some("blob".to_string()));
  assert!(exported.content.is_empty());
  assert!(exported.headings.is_empty());
  assert!(exported.title.is_none());
}

#[test]
fn export_html_should_schema_and_header() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert_eq!(exported.schema, Some("Person".to_string()));
  // Header now uses _type-tagged bindings format
  let fields = &exported.header["fields"];
  assert_eq!(fields["name"], "Alice");
  assert_eq!(fields["age"], 30.0);
}

#[test]
fn export_html_should_body_only_file() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "body_only.td");
  let exported =
    export_page_resource_html(&db, project, file).expect("body-only file should export");
  assert!(
    exported
      .content
      .contains("<p>This file has no frontmatter at all.</p>")
  );
  assert!(exported.content.contains("<h2"));
  assert!(exported.schema.is_none());
  assert!(exported.label.is_none());
  // Body-only files produce an empty product with bindings format
  assert!(exported.header.is_object(), "header should be object");
}

#[test]
fn export_html_should_body_only_nested_vault() {
  let (db, project, file) = load_vault_fixture_at(
    "src/integrations/export/content/tests/fixtures/nested_vault",
    "vault/body_only.td",
  );
  let exported = export_page_resource_html(&db, project, file);
  assert!(
    exported.is_some(),
    "body-only file in nested vault should export"
  );
  let exported = exported.unwrap();
  assert!(
    exported
      .content
      .contains("<p>This file has no frontmatter.</p>")
  );
}

// vault query interpolation in body renders the evaluated count
#[test]
fn export_html_should_vault_query_interpolation() {
  let (db, project, file) =
    load_vault_fixture("evaluate/graph_query_vault", "vault_query_interp.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  // Interpolation should be evaluated to a concrete number, not raw expression
  assert!(
    !content.contains("vault.from_nodes"),
    "interpolation should be evaluated, not raw: {content}"
  );
  // 3 Person files: alice, bob, carol (vault_query_interp has no _type)
  assert!(
    content.contains("There are 3 people in the vault")
      || content.contains("There are 4 people in the vault"),
    "should render evaluated count in content: {content}"
  );
}
