use crate::integrations::bindings::file_ref::resolve_schema_label;
use crate::integrations::export::content::{
  export_page_resource_html, export_page_resource_markdown,
};
use crate::integrations::export::frontmatter::{
  export_page_resource_nav, export_page_resource_summary,
};
use crate::tests::utils::fixture::load_local_vault;

/* resource header export */

// Schema resource exports header with _type tag and field values
#[test]
fn export_header_fields_should_include_typed_schema_fields() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  assert_eq!(
    exported.schema,
    Some("Person".to_string()),
    "schema should be Person"
  );
  assert_eq!(
    exported.header["_type"], "schema",
    "header should be _type-tagged"
  );
  let fields = exported
    .header
    .get("fields")
    .and_then(|val| val.as_object())
    .expect("header should have fields object");
  assert!(!fields.is_empty(), "fields should not be empty");
  assert_eq!(fields["name"], "Alice");
  assert_eq!(fields["age"], 30.0);
}

// Schema files return None from export
#[test]
fn export_returns_none_for_schema_should_be_none() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/Person.td");
  let result = export_page_resource_markdown(&db, project, file);
  assert!(result.is_none(), "schema should return None");
}

// Binary asset files export as blob descriptor with empty content
#[test]
fn export_asset_as_blob_descriptor_should_have_blob_schema() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "icon.svg");
  let exported = export_page_resource_markdown(&db, project, file).expect("asset should export");
  assert_eq!(exported.schema, Some("blob".to_string()));
  assert!(exported.content.is_empty(), "asset has no markdown body");
}

// Files without schema still export with body content
#[test]
fn export_schemaless_file_should_have_no_schema_and_body() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "schemaless.td");
  let exported =
    export_page_resource_markdown(&db, project, file).expect("schemaless file should export");
  assert_eq!(
    exported.schema, None,
    "schemaless file should have no schema"
  );
  assert!(
    exported.content.contains("Hello"),
    "should contain markdown body: {}",
    exported.content
  );
}

// Schemaless files with _label and _icon preserve those fields
#[test]
fn export_schemaless_file_with_label_and_icon_should_export_both() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "schemaless_with_label.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  assert_eq!(exported.schema, None);
  assert_eq!(exported.label.as_deref(), Some("My Custom Title"));
  assert!(
    exported.icon.is_some(),
    "schemaless file with _icon should have icon"
  );
  assert_eq!(exported.icon.unwrap().name, "book-open");
}

// _label: "2026-11-19" is coerced to TdDateObj but should still export as ISO string
#[test]
fn export_date_string_label_should_preserve_iso_string() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "label_with_date.td");
  let nav = export_page_resource_nav(&db, project, file).expect("should export nav");
  assert_eq!(
    nav.label.as_deref(),
    Some("2026-11-19"),
    "date-valued _label should be preserved as the ISO string"
  );
}

/* schema label resolution */

// Schema with _label field uses that label
#[test]
fn export_resolve_schema_label_should_use_label_field() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/LabeledSchema.td");
  let label = resolve_schema_label(&db, project, file);
  assert_eq!(label, "Custom Label");
}

// Schema without _label falls back to PascalCase split
#[test]
fn export_resolve_schema_label_should_fall_back_to_pascal_split() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/Person.td");
  let label = resolve_schema_label(&db, project, file);
  assert_eq!(label, "Person");
}

/* summary and nav export */

// Summary includes excerpt for body-only files
#[test]
fn export_summary_body_only_file_should_have_excerpt() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "body_only.td");
  let exported =
    export_page_resource_summary(&db, project, file).expect("body-only file should export");
  assert!(exported.schema.is_none());
  assert!(exported.excerpt.is_some());
}

// Nav export succeeds for body-only files
#[test]
fn export_nav_body_only_file_should_export() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "body_only.td");
  let exported =
    export_page_resource_nav(&db, project, file).expect("body-only file should export");
  assert!(exported.schema.is_none());
}

/* fref serialization */

// Fref fields in header serialize as ref objects
#[test]
fn export_fref_list_in_header_should_serialize_as_refs() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "book_with_frefs.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let header = &exported.header;
  assert_eq!(
    header["_type"], "schema",
    "header should be _type-tagged schema"
  );
  let fields = header
    .get("fields")
    .and_then(|val| val.as_object())
    .expect("header should have fields");

  assert_eq!(
    fields["parent"]["$kind"], "ref",
    "parent fref should serialize as ref: {}",
    fields["parent"]
  );

  let concepts = fields["concepts"]
    .as_array()
    .expect("concepts should be array");
  assert_eq!(concepts.len(), 2, "should have 2 concepts in header");
  for (index, concept) in concepts.iter().enumerate() {
    assert!(
      !concept.is_null(),
      "concept {index} should not be null: {concept}"
    );
    assert_eq!(
      concept["$kind"], "ref",
      "concept {index} should be a ref: {concept}"
    );
  }
}

// Absolute fref paths also serialize as refs
#[test]
fn export_absolute_fref_in_header_should_serialize_as_ref() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "book_with_absolute_frefs.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let header = &exported.header;
  assert_eq!(header["_type"], "schema", "header should be _type-tagged");
  let fields = header
    .get("fields")
    .and_then(|val| val.as_object())
    .expect("header should have fields");

  assert_eq!(
    fields["parent"]["$kind"], "ref",
    "absolute fref should serialize as ref: {}",
    fields["parent"]
  );

  let concepts = fields["concepts"]
    .as_array()
    .expect("concepts should be array");
  assert_eq!(concepts.len(), 2);
  for (index, concept) in concepts.iter().enumerate() {
    assert!(
      !concept.is_null(),
      "absolute fref concept {index} should not be null"
    );
    assert_eq!(
      concept["$kind"], "ref",
      "absolute fref concept {index} should serialize as ref: {concept}"
    );
  }
}

/* excerpt extraction */

// Parentheses in body text are preserved
#[test]
fn export_excerpt_should_preserve_parentheses_in_body_text() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "excerpt_with_parens.td");
  let exported = export_page_resource_summary(&db, project, file).expect("should export");
  let excerpt = exported.excerpt.expect("should have excerpt");
  assert_eq!(
    excerpt,
    "A function (also called a map) specifies a transformation."
  );
}

// Interpolation expressions are omitted so raw syntax does not leak into excerpts
#[test]
fn export_excerpt_should_suppress_interpolation_expressions() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "excerpt_with_interp.td");
  let exported = export_page_resource_summary(&db, project, file).expect("should export");
  let excerpt = exported.excerpt.expect("should have excerpt");
  assert_eq!(excerpt, "See for more details.");
}

/* SEO metadata */

// Files with _meta field export SEO title, description, and image
#[test]
fn export_extracts_seo_metadata_should_include_all_fields() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "with_meta.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let seo = exported.seo_metadata.expect("_meta should be extracted");
  assert_eq!(seo.title.as_deref(), Some("Custom SEO Title"));
  assert_eq!(seo.description.as_deref(), Some("Custom SEO description"));
  assert_eq!(seo.image.as_deref(), Some("/images/og.png"));
}

// Files without _meta have no SEO metadata
#[test]
fn export_no_seo_metadata_when_absent_should_be_none() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "valid_person.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported.seo_metadata.is_none(),
    "seo_metadata should be None when not set"
  );
}

// _meta with lang field exports lang code
#[test]
fn export_meta_lang_should_include_lang_field() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "meta_with_lang.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let seo = exported
    .seo_metadata
    .expect("seo_metadata should be present");
  assert_eq!(seo.lang.as_deref(), Some("vi"));
  assert_eq!(seo.title.as_deref(), Some("Người Việt"));
}
