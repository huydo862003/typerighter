use std::collections::HashSet;

use crate::db::derived::evaluate::utils::construct_from_node;
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::derived::parse_file::parse_file;
use crate::tests::utils::diagnostic::render_diagnostics_section;
use crate::tests::utils::fixture::load_vault_fixture;
use crate::tests::utils::obj::render_obj;

use super::super::utils::render_list_number_construct;

/* product and list construct */

// constructing a product typ from a valid mapping node extracts the name field
#[test]
fn product_typ_should_construct_from_mapping_node() {
  let (db, project, target_file) = load_vault_fixture("evaluate/my_vault", "valid_person.td");
  let root = parse_file(&db, project, target_file).value(&db).ast.clone();
  let scope = get_file_runtime_scope(&db, project, target_file);
  let mut diagnostics = vec![];
  let value_str = match construct_from_node(&db, root, scope, &mut diagnostics) {
    Some(obj) => render_obj(&db, &obj, &mut HashSet::new(), false),
    None => "none".to_string(),
  };
  let output = format!(
    "value: {value_str}\n{}",
    render_diagnostics_section(&diagnostics)
  );
  assert_eq!(
    output,
    r#"value: Person {
  _content: ""
  _type: type(schema Person [age, name])
  age: 30
  name: "Alice"
}
diagnostics: []"#
  );
}

// constructing a list typ with matching number items succeeds
#[test]
fn list_typ_should_construct_from_matching_items() {
  let output = render_list_number_construct(&[1.0, 2.0]);
  assert_eq!(output, r#"Some([1, 2])"#);
}
