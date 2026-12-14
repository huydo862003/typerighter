use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::types::TdRuntimeObj;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::obj::render_obj;
use std::collections::HashSet;

// lazy fref field access traverses the circular reference without panicking
#[test]
fn circular_fref_should_allow_lazy_field_access() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "circular_a.td");
  let symbol = file_symbol(&db, project, file)
    .get()
    .value(&db)
    .value
    .expect("symbol");
  let root = evaluate_resource(&db, symbol)
    .get()
    .value(&db)
    .value
    .as_ref()
    .expect("object");
  let render = |obj: Option<_>| match obj {
    Some(obj) => render_obj(&db, &obj, &mut HashSet::new(), false),
    None => "none".to_string(),
  };
  let friend_name = root
    .get_owned_field(&db, "friend")
    .and_then(|friend| friend.get_owned_field(&db, "name"));
  let friend_friend_name = root
    .get_owned_field(&db, "friend")
    .and_then(|friend| friend.get_owned_field(&db, "friend"))
    .and_then(|friend| friend.get_owned_field(&db, "name"));
  let output = format!(
    "friend.name: {}\nfriend.friend.name: {}",
    render(friend_name),
    render(friend_friend_name),
  );
  assert_eq!(
    output,
    r#"friend.name: "Bob"
friend.friend.name: "Alice""#
  );
}
