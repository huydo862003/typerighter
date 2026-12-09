use super::utils::render_dunder_method_signatures;

/* dunder methods */

// custom container schema exposes __index__ and __call__ signatures from its vtable
#[test]
fn dunder_methods_should_expose_call_and_index_signatures() {
  let output = render_dunder_method_signatures();
  assert_eq!(
    output,
    r#"index_matches: true
index_typ: fn(string) -> string
call_matches: true
call_typ: fn(string) -> string
call_diagnostics: []"#
  );
}
