use crate::db::utils::path::resolve_fref_path;
use std::path::{Path, PathBuf};

/* absolute paths (vault-relative) */

#[test]
// /path resolves to vault_root/path
fn resolve_fref_path_should_resolve_absolute_path_relative_to_vault_root() {
  let input = "/articles/intro.td";
  let expected_output = Some(PathBuf::from("/project/vault/articles/intro.td"));
  let output = resolve_fref_path(
    input,
    Path::new("/project/vault/articles/webrtc"),
    Path::new("/project/vault"),
  );
  assert_eq!(output, expected_output);
}

#[test]
// vault at project root - /path resolves to /project/path
fn resolve_fref_path_should_resolve_absolute_path_when_vault_at_project_root() {
  let input = "/articles/intro.td";
  let expected_output = Some(PathBuf::from("/project/articles/intro.td"));
  let output = resolve_fref_path(input, Path::new("/project/articles"), Path::new("/project"));
  assert_eq!(output, expected_output);
}

/* relative paths */

#[test]
// ./peer.td resolves relative to source file directory
fn resolve_fref_path_should_resolve_dot_relative_path_from_source_dir() {
  let input = "./peer.td";
  let expected_output = Some(PathBuf::from("/project/vault/articles/webrtc/peer.td"));
  let output = resolve_fref_path(
    input,
    Path::new("/project/vault/articles/webrtc"),
    Path::new("/project/vault"),
  );
  assert_eq!(output, expected_output);
}

#[test]
// ../intro.td resolves one level up from source file directory
fn resolve_fref_path_should_resolve_parent_relative_path_from_source_dir() {
  let input = "../intro.td";
  let expected_output = Some(PathBuf::from("/project/vault/articles/intro.td"));
  let output = resolve_fref_path(
    input,
    Path::new("/project/vault/articles/webrtc"),
    Path::new("/project/vault"),
  );
  assert_eq!(output, expected_output);
}

/* bare paths (no prefix) */

#[test]
// bare path with no prefix returns None
fn resolve_fref_path_should_return_none_for_bare_path() {
  let input = "intro.td";
  let output = resolve_fref_path(
    input,
    Path::new("/project/vault/articles"),
    Path::new("/project/vault"),
  );
  assert_eq!(output, None);
}
