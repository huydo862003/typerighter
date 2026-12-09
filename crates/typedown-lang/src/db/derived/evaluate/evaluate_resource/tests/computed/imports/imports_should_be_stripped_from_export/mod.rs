use crate::integrations::export::export_page_resource_markdown;
use crate::tests::utils::fixture::load_relative_vault;

// _imports key is stripped from the exported markdown header
#[test]
fn imports_should_be_stripped_from_export() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "with_imports.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("file should export");
  let output = serde_json::to_string_pretty(&exported.header).expect("header should serialize");
  assert_eq!(
    output,
    r##"{
  "_type": "product",
  "fields": {
    "brand": "#4F6BCA"
  }
}"##
  );
}
