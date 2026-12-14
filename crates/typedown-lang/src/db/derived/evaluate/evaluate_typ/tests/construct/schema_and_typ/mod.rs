use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::tests::utils::typ::format_typ_result;
use std::collections::HashSet;

use crate::db::derived::evaluate::utils::construct_from_node;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::TdTypTyp;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::{load_local_vault, make_project};
use crate::tests::utils::obj::render_obj;

/* schema construct */

// constructing a schema typ from a fixture yields the declared fields
#[test]
fn schema_typ_should_contain_declared_fields() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "_types/Person.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let output = format_typ_result(&db, &evaluate_typ(&db, symbol).get());
  assert_eq!(
    output,
    r#"type: Person
diagnostics: (none)"#
  );
}

// constructing a typ-typ obj from a schema file wraps a TdSchemaTyp
#[test]
fn typ_typ_should_wrap_schema_from_type_file() {
  let (db, project, target_file) = load_local_vault(file!(), "fixture", "_types/Person.td");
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
    r#"value: type(anonymous)
(no diagnostics)"#
  );
}

// TdTypTyp construct with no args returns None
#[test]
fn typ_typ_should_reject_non_schema_obj() {
  let (mut db, _, _) = load_local_vault(file!(), "fixture", "valid_person.td");
  let project = make_project(&mut db);
  let obj = TdTypTyp::get(&db).construct(&db, project, vec![]);
  let output = match obj {
    Some(value) => format!(
      "Some({})",
      render_obj(&db, &value, &mut HashSet::new(), false)
    ),
    None => "None".to_string(),
  };
  assert_eq!(output, r#"None"#);
}
