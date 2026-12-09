use crate::db::utils::path::strip_content_extension;

#[test]
fn strip_content_extension_should_strip_td() {
  let input = "file.td";
  let expected_output = "file";
  let output = strip_content_extension(input);
  assert_eq!(output, expected_output);
}

#[test]
fn strip_content_extension_should_strip_td_from_path() {
  let input = "path/to/file.td";
  let expected_output = "path/to/file";
  let output = strip_content_extension(input);
  assert_eq!(output, expected_output);
}

#[test]
fn strip_content_extension_should_strip_md() {
  let input = "file.md";
  let expected_output = "file";
  let output = strip_content_extension(input);
  assert_eq!(output, expected_output);
}

#[test]
fn strip_content_extension_should_preserve_other_extension() {
  let input = "file.txt";
  let expected_output = "file.txt";
  let output = strip_content_extension(input);
  assert_eq!(output, expected_output);
}

#[test]
fn strip_content_extension_should_preserve_no_extension() {
  let input = "file";
  let expected_output = "file";
  let output = strip_content_extension(input);
  assert_eq!(output, expected_output);
}
