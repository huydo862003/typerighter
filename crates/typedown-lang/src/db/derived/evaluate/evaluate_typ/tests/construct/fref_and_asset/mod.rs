use std::collections::HashSet;

use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::actual_node_typ::actual_node_typ;
use crate::db::types::TdTypEnum;
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::{get_field_node, load_local_vault};
use crate::tests::utils::obj::render_obj;
use crate::tests::utils::typ::format_typ_result;

fn render_asset_typ_and_resource(caller_file: &str, subdir: &str, file: &str) -> String {
  let (db, project, target_file) = load_local_vault(caller_file, subdir, file);
  let symbol = file_symbol(&db, project, target_file)
    .get()
    .value(&db)
    .value
    .unwrap();
  let is_asset = symbol.value(&db).kind.is_asset();
  let typ_result = evaluate_typ(&db, symbol).get();
  let is_blob_typ = typ_result
    .value(&db)
    .typ
    .as_ref()
    .is_some_and(|typ| matches!(typ, TdTypEnum::TdBlobTyp(_)));
  let resource_result = evaluate_resource(&db, symbol).get();
  let resource_str = match resource_result.value(&db).value.clone() {
    Some(obj) => render_obj(&db, &obj, &mut HashSet::new(), false),
    None => "none".to_string(),
  };
  format!(
    "is_asset: {is_asset}\nis_blob_typ: {is_blob_typ}\n{}\nresource: {resource_str}\n{}",
    format_typ_result(&db, &typ_result),
    format_diagnostics(&resource_result.value(&db).diagnostics, None)
  )
}

/* fref and asset */
// following an fref field resolves to the referenced schema typ by name
#[test]
fn fref_should_resolve_to_referenced_typ() {
  let (db, project, target_file) = load_local_vault(file!(), "fixture", "with_fref.td");
  let root = &parse_file(&db, project, target_file).get().value(&db).ast;
  let field_node = get_field_node(root, "friend");
  let typ_result = actual_node_typ(&db, field_node).get();
  let output = format_typ_result(&db, &typ_result);
  assert_eq!(
    output,
    r#"type: Person
diagnostics: (none)"#
  );
}

// evaluating an SVG asset file returns a blob typ with the correct format field
#[test]
fn asset_file_should_return_blob_typ_with_format() {
  let output = render_asset_typ_and_resource(file!(), "fixture", "icon.svg");
  assert_eq!(
    output,
    r#"is_asset: true
is_blob_typ: true
type: blob
diagnostics: (none)
resource: blob(format="svg")
(no diagnostics)"#
  );
}
