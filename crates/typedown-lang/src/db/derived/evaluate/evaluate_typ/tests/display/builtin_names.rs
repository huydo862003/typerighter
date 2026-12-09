use super::super::utils::render_builtin_display_names;

/* builtin type display names */

// each builtin typ displays with its canonical lowercase name
#[test]
fn builtin_typs_should_display_canonical_names() {
  let output = render_builtin_display_names();
  assert_eq!(
    output,
    r#"string
number
boolean
date
datetime
time
list
dict
type
schema
never
null"#
  );
}
