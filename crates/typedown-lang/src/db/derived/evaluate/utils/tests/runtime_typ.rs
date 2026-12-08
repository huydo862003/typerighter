use super::utils::render_runtime_typ_mappings;

/* runtime_typ */

// constructible static types resolve to their runtime counterparts while abstract types return None
#[test]
fn runtime_typ_should_resolve_constructible_types_and_reject_abstract_types() {
  let output = render_runtime_typ_mappings();
  assert_eq!(
    output,
    r#"lit_string -> Some(string)
lit_number -> Some(number)
lit_bool -> Some(boolean)
string -> Some(string)
number -> Some(number)
boolean -> Some(boolean)
list -> None
dict -> None
null -> Some(null)
list[string] -> Some(list[string])
dict[string, number] -> Some(dict[string, number])
type -> Some(type)
sum -> None
never -> None
product -> None"#
  );
}
