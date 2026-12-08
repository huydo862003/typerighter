use crate::db::utils::format::kebab_to_pascal;

/* multi-segment conversion */

#[test]
// single hyphenated segment pair
fn kebab_to_pascal_should_capitalize_each_segment() {
  let input = "video-embed";
  let expected_output = "VideoEmbed";
  let output = kebab_to_pascal(input);
  assert_eq!(output, expected_output);
}

#[test]
// three-segment kebab string
fn kebab_to_pascal_should_handle_multiple_segments() {
  let input = "my-custom-chart";
  let expected_output = "MyCustomChart";
  let output = kebab_to_pascal(input);
  assert_eq!(output, expected_output);
}

/* single word */

#[test]
// single lowercase word needs initial cap
fn kebab_to_pascal_should_pass_through_single_word() {
  let input = "chart";
  let expected_output = "Chart";
  let output = kebab_to_pascal(input);
  assert_eq!(output, expected_output);
}

#[test]
// already-PascalCase input passes through unchanged
fn kebab_to_pascal_should_preserve_already_pascal() {
  let input = "VideoEmbed";
  let expected_output = "VideoEmbed";
  let output = kebab_to_pascal(input);
  assert_eq!(output, expected_output);
}
