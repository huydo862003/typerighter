use crate::db::utils::path::resolve_md_link_path;
use std::path::{Path, PathBuf};

/* absolute paths with base_path stripping */

#[test]
// /alice.td with base "/" resolves to vault/alice.td
fn resolve_md_link_path_should_resolve_absolute_path_with_root_base() {
  let input = "/alice.td";
  let expected_output = PathBuf::from("/vault/alice.td");
  let output = resolve_md_link_path(input, Path::new("/vault/sub"), Path::new("/vault"), "/");
  assert_eq!(output, expected_output);
}

#[test]
// /docs/alice.td with base "/docs" strips base prefix
fn resolve_md_link_path_should_strip_base_path_from_absolute_url() {
  let input = "/docs/alice.td";
  let expected_output = PathBuf::from("/vault/alice.td");
  let output = resolve_md_link_path(input, Path::new("/vault/sub"), Path::new("/vault"), "/docs");
  assert_eq!(output, expected_output);
}

#[test]
// base path without leading slash is normalized before stripping
fn resolve_md_link_path_should_accept_base_path_without_leading_slash() {
  let input = "/docs/alice.td";
  let expected_output = PathBuf::from("/vault/alice.td");
  let output = resolve_md_link_path(input, Path::new("/vault/sub"), Path::new("/vault"), "docs");
  assert_eq!(output, expected_output);
}

#[test]
// base path with trailing slash is normalized before stripping
fn resolve_md_link_path_should_accept_base_path_with_trailing_slash() {
  let input = "/docs/alice.td";
  let expected_output = PathBuf::from("/vault/alice.td");
  let output = resolve_md_link_path(
    input,
    Path::new("/vault/sub"),
    Path::new("/vault"),
    "/docs/",
  );
  assert_eq!(output, expected_output);
}

#[test]
// non-matching base path does not strip prefix
fn resolve_md_link_path_should_not_strip_non_matching_base_path() {
  let input = "/articles/alice.td";
  let expected_output = PathBuf::from("/vault/articles/alice.td");
  let output = resolve_md_link_path(input, Path::new("/vault/sub"), Path::new("/vault"), "/blog");
  assert_eq!(output, expected_output);
}

/* relative paths */

#[test]
// bare relative path resolves relative to source directory
fn resolve_md_link_path_should_resolve_bare_relative_path_from_source_dir() {
  let input = "alice.td";
  let expected_output = PathBuf::from("/vault/sub/alice.td");
  let output = resolve_md_link_path(input, Path::new("/vault/sub"), Path::new("/vault"), "/");
  assert_eq!(output, expected_output);
}

#[test]
// ./alice.td resolves relative to source directory
fn resolve_md_link_path_should_resolve_dot_relative_path_from_source_dir() {
  let input = "./alice.td";
  let expected_output = PathBuf::from("/vault/sub/alice.td");
  let output = resolve_md_link_path(input, Path::new("/vault/sub"), Path::new("/vault"), "/");
  assert_eq!(output, expected_output);
}

#[test]
// ../alice.td resolves one level up from source directory
fn resolve_md_link_path_should_resolve_parent_relative_path() {
  let input = "../alice.td";
  let expected_output = PathBuf::from("/vault/sub/alice.td");
  let output = resolve_md_link_path(
    input,
    Path::new("/vault/sub/deep"),
    Path::new("/vault"),
    "/",
  );
  assert_eq!(output, expected_output);
}
