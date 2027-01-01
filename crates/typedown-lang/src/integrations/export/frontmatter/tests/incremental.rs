use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::types::TdRuntimeObj;
use crate::db::types::{File, FileHandle, FileMetadata, Project};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::integrations::export::content::export_page_resource_markdown;
use std::path::PathBuf;
use typedown_types::HashMap;
use typedown_types::istr::IStr;

/* incremental update */

// Adding _icon to a schema after initial export must not cause a cycle or panic
#[test]
fn export_incremental_add_icon_to_schema_should_not_cycle() {
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };

  let vault = PathBuf::from("/test_vault");
  let schema_path = vault.join("vault/_types/MySchema.td");
  let config_path = vault.join("typedown.yaml");
  let content_path = vault.join("vault/page.td");

  let meta = || FileMetadata::default();

  let schema_file = File::new(
    &mut db,
    FileHandle::Content(
      schema_path.clone(),
      r#"---
_type: schema
properties:
  name:
    type: string
---
"#
      .to_string(),
      meta(),
    ),
  );
  let config_file = File::new(
    &mut db,
    FileHandle::Content(
      config_path.clone(),
      r#"version: "1.0.0"
vault:
  root_dir: "vault"
"#
      .to_string(),
      meta(),
    ),
  );
  let content_file = File::new(
    &mut db,
    FileHandle::Content(
      content_path.clone(),
      r#"---
_type: MySchema
name: "Alice"
---
"#
      .to_string(),
      meta(),
    ),
  );

  let files: HashMap<PathBuf, File> = [
    (schema_path.clone(), schema_file),
    (config_path.clone(), config_file),
    (content_path.clone(), content_file),
  ]
  .into_iter()
  .collect();
  let project = Project::new(&mut db, vault.clone(), files, None);

  let symbol = file_symbol(&db, project, schema_file)
    .value(&db)
    .value
    .unwrap();
  let result = evaluate_typ(&db, symbol);
  assert!(
    result.value(&db).diagnostics.is_empty(),
    "{:?}",
    result.value(&db).diagnostics
  );
  assert!(
    result
      .value(&db)
      .typ
      .as_ref()
      .unwrap()
      .get_builtin_field(&db, IStr::constant_builtin_icon())
      .is_none()
  );

  let exported = export_page_resource_markdown(&db, project, content_file).expect("should export");
  assert_eq!(exported.schema.as_deref(), Some("MySchema"));

  schema_file.value_mut(&mut db).handle = FileHandle::Content(
    schema_path.clone(),
    r#"---
_type: schema
_icon: icon.book
properties:
  name:
    type: string
---
"#
    .to_string(),
    meta(),
  );

  let symbol2 = file_symbol(&db, project, schema_file)
    .value(&db)
    .value
    .unwrap();
  let result2 = evaluate_typ(&db, symbol2);
  assert!(
    result2.value(&db).diagnostics.clone().is_empty(),
    "after adding _icon: {:?}",
    result2.value(&db).diagnostics.clone()
  );
  assert!(
    result2
      .value(&db)
      .typ
      .as_ref()
      .unwrap()
      .get_builtin_field(&db, IStr::constant_builtin_icon())
      .is_some(),
    "should have _icon after mutation"
  );

  let exported2 = export_page_resource_markdown(&db, project, content_file)
    .expect("should export after mutation");
  assert_eq!(exported2.schema.as_deref(), Some("MySchema"));
}
