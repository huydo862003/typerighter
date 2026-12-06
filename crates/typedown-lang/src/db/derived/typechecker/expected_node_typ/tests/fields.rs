use super::get_field_node;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::{
  derived::parse_file::parse_file, derived::typechecker::expected_node_typ::expected_node_typ,
  fixtures::load_vault_fixture,
};

#[test]
fn expected_node_typ_known_field_returns_member() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "valid_person.td");
  let name_node =
    get_field_node(&db, project, file, "name").expect("valid_person.td should have a 'name' field");

  let result = expected_node_typ(&db, name_node);

  assert!(
    result.diagnostics(&db).is_empty(),
    "expected no diagnostics, got: {:?}",
    result.diagnostics(&db)
  );
  let typ = result
    .typ(&db)
    .expect("'name' field should have a declared type");
  assert_eq!(
    typ.display_name(&db),
    "string",
    "expected declared type 'string', got '{}'",
    typ.display_name(&db)
  );
}

#[test]
fn expected_node_typ_untyped_mapping_returns_none() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "literal_value.td");
  let root = parse_file(&db, project, file).ast(&db);

  let result = expected_node_typ(&db, root);

  assert!(
    result.typ(&db).is_none(),
    "untyped mapping root should have no declared member"
  );
}

#[test]
fn expected_node_typ_no_frontmatter_returns_product() {
  let (db, project, file) = load_vault_fixture("typecheck/my_vault", "no_frontmatter.td");
  let root = parse_file(&db, project, file).ast(&db);

  let result = expected_node_typ(&db, root);
  let typ = result
    .typ(&db)
    .expect("schemaless file should return a type");
  assert!(
    typ.is_td_product_typ(),
    "schemaless file should return a product type"
  );
}
