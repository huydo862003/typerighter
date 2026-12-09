use crate::db::utils::path::is_content_file;
use std::path::Path;

#[test]
fn is_content_file_should_accept_td_extension() {
  let input = Path::new("file.td");
  let output = is_content_file(input);
  assert!(output);
}

#[test]
fn is_content_file_should_accept_td_in_nested_path() {
  let input = Path::new("path/to/file.td");
  let output = is_content_file(input);
  assert!(output);
}

#[test]
fn is_content_file_should_accept_md_extension() {
  let input = Path::new("file.md");
  let output = is_content_file(input);
  assert!(output);
}

#[test]
fn is_content_file_should_reject_txt_extension() {
  let input = Path::new("file.txt");
  let output = is_content_file(input);
  assert!(!output);
}

#[test]
fn is_content_file_should_reject_no_extension() {
  let input = Path::new("file");
  let output = is_content_file(input);
  assert!(!output);
}

#[test]
fn is_content_file_should_reject_yaml_extension() {
  let input = Path::new("file.yaml");
  let output = is_content_file(input);
  assert!(!output);
}

#[test]
fn is_content_file_should_reject_image_extension() {
  let input = Path::new("file.png");
  let output = is_content_file(input);
  assert!(!output);
}
