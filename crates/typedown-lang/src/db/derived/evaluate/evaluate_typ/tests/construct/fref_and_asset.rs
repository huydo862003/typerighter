use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::actual_node_typ::actual_node_typ;
use crate::tests::utils::fixture::{get_field_node, load_vault_fixture};
use crate::tests::utils::typ::render_typ_result;

use super::super::utils::render_asset_typ_and_resource;

/* fref and asset */
// following an fref field resolves to the referenced schema typ by name
#[test]
fn fref_should_resolve_to_referenced_typ() {
  let (db, project, target_file) = load_vault_fixture("evaluate/my_vault", "with_fref.td");
  let root = parse_file(&db, project, target_file).value(&db).ast.clone();
  let field_node = get_field_node(&root, "friend");
  let typ_result = actual_node_typ(&db, field_node);
  let output = render_typ_result(&db, &typ_result);
  assert_eq!(
    output,
    r#"typ:
  schema Person
  parent: Object
  fields:
    age: number
    name: string
diagnostics: []"#
  );
}

// evaluating an SVG asset file returns a blob typ with the correct format field
#[test]
fn asset_file_should_return_blob_typ_with_format() {
  let output = render_asset_typ_and_resource("evaluate/my_vault", "icon.svg");
  assert_eq!(
    output,
    r#"is_asset: true
is_blob_typ: true
typ: blob
diagnostics: []
resource: blob(format="svg")
diagnostics: []"#
  );
}
