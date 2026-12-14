use std::collections::HashSet;

use crate::db::derived::get_builtin_typs::{get_bool_typ, get_number_typ, get_string_typ};
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::{TdBoolObj, TdNumberObj, TdObjEnum, TdStringObj};
use crate::tests::utils::evaluate::render_inline_resource;
use crate::tests::utils::fixture::{make_db, make_project};
use crate::tests::utils::obj::render_obj;

fn render_optional_obj(db: &crate::db::TypedownDatabase, obj: Option<TdObjEnum<'_>>) -> String {
  match obj {
    Some(value) => format!(
      "Some({})",
      render_obj(db, &value, &mut HashSet::new(), false)
    ),
    None => "None".to_string(),
  }
}

/* primitive construct */

// constructing a string typ with a matching string obj returns the value
#[test]
fn string_typ_should_construct_from_matching_obj() {
  let mut db = make_db();
  let project = make_project(&mut db);
  let obj = get_string_typ(&db).get().construct(
    &db,
    project,
    vec![TdStringObj::new(&db, "hello".to_string()).into()],
  );
  let output = render_optional_obj(&db, obj);
  assert_eq!(output, r#"Some("hello")"#);
}

// constructing a number typ with a matching number obj returns the value
#[test]
fn number_typ_should_construct_from_matching_obj() {
  let mut db = make_db();
  let project = make_project(&mut db);
  let obj =
    get_number_typ(&db)
      .get()
      .construct(&db, project, vec![TdNumberObj::new(&db, 42.0).into()]);
  let output = render_optional_obj(&db, obj);
  assert_eq!(output, r#"Some(42)"#);
}

// constructing a bool typ with a matching bool obj returns the value
#[test]
fn bool_typ_should_construct_from_matching_obj() {
  let mut db = make_db();
  let project = make_project(&mut db);
  let obj = get_bool_typ(&db)
    .get()
    .construct(&db, project, vec![TdBoolObj::new(&db, true).into()]);
  let output = render_optional_obj(&db, obj);
  assert_eq!(output, r#"Some(true)"#);
}

// constructing a string typ with a mismatched number obj returns None
#[test]
fn string_typ_should_reject_mismatched_argument_type() {
  let mut db = make_db();
  let project = make_project(&mut db);
  let obj =
    get_string_typ(&db)
      .get()
      .construct(&db, project, vec![TdNumberObj::new(&db, 42.0).into()]);
  let output = render_optional_obj(&db, obj);
  assert_eq!(output, r#"None"#);
}

// a plain mapping node with no schema annotation falls back to dict construction
#[test]
fn object_node_should_fallback_to_dict_construct() {
  let output = render_inline_resource(
    r#"---
name: "Alice"
age: 42
---"#,
  );
  assert_eq!(
    output,
    r#"symbol_kind: resource
value: product({ age: 42, name: "Alice" }) {
  _content: ""
  age: 42
  name: "Alice"
}
(no diagnostics)"#
  );
}
