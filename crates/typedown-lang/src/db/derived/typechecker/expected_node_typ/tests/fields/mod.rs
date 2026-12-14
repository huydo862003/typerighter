use crate::db::derived::parse_file::parse_file;
use crate::db::derived::typechecker::expected_node_typ::expected_node_typ;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::typ::format_typ_result;
use crate::tests::utils::typecheck::expect_field_typ;

fn expect_root_typ(caller_file: &str, subdir: &str, file: &str) -> String {
  let (db, project, td_file) = load_local_vault(caller_file, subdir, file);
  let root = parse_file(&db, project, td_file)
    .get()
    .value(&db)
    .ast
    .clone();
  let result = expected_node_typ(&db, root).get();
  format_typ_result(&db, &result)
}

/* typed schema fields */

// Known field on a typed schema returns the declared member type
#[test]
fn known_field_should_return_member_typ() {
  let output = expect_field_typ(file!(), "fixture", "valid_person.td", "name");
  assert_eq!(
    output,
    r#"type: string
diagnostics: (none)"#
  );
}

/* untyped mappings */

// Untyped mapping root has no expected type
#[test]
fn untyped_mapping_should_return_no_typ() {
  let output = expect_root_typ(file!(), "fixture", "literal_value.td");
  assert_eq!(
    output,
    r#"type: <none>
diagnostics: (none)"#
  );
}

/* schemaless files */

// File with no frontmatter returns a product type
#[test]
fn no_frontmatter_should_return_product_typ() {
  let output = expect_root_typ(file!(), "fixture", "no_frontmatter.td");
  assert_eq!(
    output,
    r#"type: {}
diagnostics: (none)"#
  );
}
