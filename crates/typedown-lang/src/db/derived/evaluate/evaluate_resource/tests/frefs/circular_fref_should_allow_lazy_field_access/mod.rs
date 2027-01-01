use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::types::TdRuntimeObj;
use crate::tests::utils::fixture::load_local_vault;
use crate::tests::utils::obj::render_obj;
use typedown_types::HashSet;
use typedown_types::istr::IStr;

// lazy fref field access traverses the circular reference without panicking
#[test]
fn circular_fref_should_allow_lazy_field_access() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "circular_a.td");
  let symbol = file_symbol(&db, project, file)
    .value(&db)
    .value
    .expect("symbol");
  let root = evaluate_resource(&db, symbol)
    .value(&db)
    .value
    .as_ref()
    .expect("object");
  let render = |obj: Option<_>| match obj {
    Some(obj) => render_obj(&db, &obj, &mut HashSet::default(), false),
    None => "none".to_string(),
  };
  let friend_name = root
    .get_owned_field(&db, IStr::new("friend"))
    .and_then(|friend| friend.get_owned_field(&db, IStr::constant_name()));
  let friend_friend_name = root
    .get_owned_field(&db, IStr::new("friend"))
    .and_then(|friend| friend.get_owned_field(&db, IStr::new("friend")))
    .and_then(|friend| friend.get_owned_field(&db, IStr::constant_name()));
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
