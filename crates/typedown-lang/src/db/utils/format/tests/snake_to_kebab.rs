use crate::db::utils::format::snake_to_kebab;

/* underscore replacement */

#[test]
// two-segment snake_case string
fn snake_to_kebab_should_replace_underscores_with_hyphens() {
  let input = "layout_top";
  let expected_output = "layout-top";
  let output = snake_to_kebab(input);
  assert_eq!(output, expected_output);
}

#[test]
// three-segment snake_case string
fn snake_to_kebab_should_handle_multiple_underscores() {
  let input = "doc_content_after";
  let expected_output = "doc-content-after";
  let output = snake_to_kebab(input);
  assert_eq!(output, expected_output);
}

/* no-op cases */

#[test]
// single word without underscores is unchanged
fn snake_to_kebab_should_pass_through_no_underscores() {
  let input = "sidebar";
  let expected_output = "sidebar";
  let output = snake_to_kebab(input);
  assert_eq!(output, expected_output);
}
