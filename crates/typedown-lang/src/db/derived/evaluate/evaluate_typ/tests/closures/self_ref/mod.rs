use std::collections::HashSet;

use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::obj::render_obj;

/* closure self-reference */

// a closure that references its defining file's self field evaluates correctly
#[test]
fn closure_self_ref_should_evaluate_using_defining_file_scope() {
  let (db, project, target_file) = load_local_vault(file!(), "fixture", "closure_self_ref.td");
  let symbol = file_symbol(&db, project, target_file)
    .get()
    .value(&db)
    .value
    .expect("file_symbol should return a symbol");
  let result = evaluate_resource(&db, symbol).get();
  let value_str = match result.value(&db).value.as_ref() {
    Some(obj) => render_obj(&db, obj, &mut HashSet::new(), false),
    None => "none".to_string(),
  };
  let output = format!(
    "value: {value_str}\n{}",
    format_diagnostics(&result.value(&db).diagnostics, None)
  );
  assert_eq!(
    output,
    r#"value: TwoNums {
  _content: ""
  _type: type(TwoNums)
  a: 30
  b: 31
}
(no diagnostics)"#
  );
}
