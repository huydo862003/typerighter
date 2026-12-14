use std::collections::HashSet;

use crate::db::derived::evaluate::utils::construct_from_node;
use crate::db::derived::get_builtin_typs::{get_list_typ, get_number_typ};
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::{LazyTyp, TdNumberObj, TdObjEnum, TdTypEnum};
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::{load_local_vault, make_db, make_project};
use crate::tests::utils::obj::render_obj;

/* product and list construct */

// constructing a product typ from a valid mapping node extracts the name field
#[test]
fn product_typ_should_construct_from_mapping_node() {
  let (db, project, target_file) = load_local_vault(file!(), "fixture", "valid_person.td");
  let root = parse_file(&db, project, target_file)
    .get()
    .value(&db)
    .ast
    .clone();
  let scope = get_file_runtime_scope(&db, project, target_file).get();
  let mut diagnostics = vec![];
  let value_str = match construct_from_node(&db, root, scope, &mut diagnostics) {
    Some(obj) => render_obj(&db, &obj, &mut HashSet::new(), false),
    None => "none".to_string(),
  };
  let output = format!(
    "value: {value_str}
{}",
    format_diagnostics(&diagnostics, None)
  );
  assert_eq!(
    output,
    r#"value: Person {
  _content: ""
  _type: type(Person)
  age: 30
  name: "Alice"
}
(no diagnostics)"#
  );
}

// constructing a list typ with matching number items succeeds
#[test]
fn list_typ_should_construct_from_matching_items() {
  let mut db = make_db();
  let project = make_project(&mut db);
  let list_num = TdTypEnum::from(get_list_typ(&db).get())
    .instantiate(&db, vec![LazyTyp::eager(get_number_typ(&db).get().into())]);
  let items: Vec<TdObjEnum> = [1.0, 2.0]
    .iter()
    .map(|value| TdNumberObj::new(&db, *value).into())
    .collect();
  let obj = list_num.value(&db).typ.construct(&db, project, items);
  let output = match obj {
    Some(value) => format!(
      "Some({})",
      render_obj(&db, &value, &mut HashSet::new(), false)
    ),
    None => "None".to_string(),
  };
  assert_eq!(output, r#"Some([1, 2])"#);
}
