use std::path::{Component, Path, PathBuf};

pub fn is_external_url(url: &str) -> bool {
  url.starts_with("http://")
    || url.starts_with("https://")
    || url.starts_with("//")
    || url.starts_with("mailto:")
}

/// Whether a path has a content file extension (.td or .md)
pub fn is_content_file(path: &Path) -> bool {
  path
    .extension()
    .and_then(|extension| extension.to_str())
    .is_some_and(|ext| ext == "td" || ext == "md")
}

/// Whether a path is inside an underscore-prefixed directory (e.g. `_types`, `_partials`)
// These are excluded from content discovery
pub fn is_internal_file(path: &Path) -> bool {
  is_content_file(path)
    && path.parent().is_some_and(|path| {
      path.components().any(|component| {
        component
          .as_os_str()
          .to_str()
          .is_some_and(|string| string.starts_with('_'))
      })
    })
}

/// Whether a path is located inside a `_types` directory anywhere in the vault
pub fn is_typ_file(path: &Path) -> bool {
  is_content_file(path)
    && path
      .components()
      .any(|component| component.as_os_str() == "_types")
}

/// Strip a content file extension (.td or .md) from a string
pub fn strip_content_extension(string: &str) -> &str {
  string
    .strip_suffix(".td")
    .or_else(|| string.strip_suffix(".md"))
    .unwrap_or(string)
}

/// Join `base` with `relative` and collapse `.` and `..` components
pub fn normalize_joined_path(base: &Path, relative: &str) -> PathBuf {
  let joined = base.join(relative);
  let mut result = PathBuf::new();
  for component in joined.components() {
    match component {
      Component::CurDir => {}
      Component::ParentDir => {
        result.pop();
      }
      other => result.push(other),
    }
  }
  result
}

/// Resolve a fref path string to an absolute file system path
/// - Paths starting with `/` are resolved relative to `vault_root`
/// - Paths starting with `./` or `../` are resolved relative to `source_file_dir`
pub fn resolve_fref_path(path: &str, source_file_dir: &Path, vault_root: &Path) -> Option<PathBuf> {
  let cleaned_path = path.split(['?', '#']).next().unwrap_or(path);

  if cleaned_path.starts_with("./") || cleaned_path.starts_with("../") {
    Some(normalize_joined_path(source_file_dir, cleaned_path))
  } else if cleaned_path.starts_with("/") {
    // Handles absolute paths starting with `/` (strip leading slash before joining)
    Some(vault_root.join(cleaned_path.trim_start_matches('/')))
  } else {
    None
  }
}

/// Resolve a markdown link/media URL to a vault file path
pub fn resolve_md_link_path(
  url: &str,
  source_file_dir: &Path,
  vault_root: &Path,
  base_path: &str,
) -> PathBuf {
  let cleaned_url = url.split(['?', '#']).next().unwrap_or(url);

  if cleaned_url.starts_with("./") || cleaned_url.starts_with("../") {
    normalize_joined_path(source_file_dir, cleaned_url)
  } else if cleaned_url.starts_with('/') {
    let stripped = cleaned_url.trim_start_matches('/');
    let normalized_base = base_path.trim_start_matches('/').trim_end_matches('/');
    let vault_relative = if !normalized_base.is_empty() && stripped.starts_with(normalized_base) {
      stripped[normalized_base.len()..].trim_start_matches('/')
    } else {
      stripped
    };
    vault_root.join(vault_relative)
  } else {
    source_file_dir.join(cleaned_url)
  }
}

/// Prepend a base path to a vault-relative path to produce a URL
pub fn prepend_base_path(base_path: &str, vault_path: &str) -> String {
  if base_path == "/" {
    format!("/{vault_path}")
  } else {
    format!("{base_path}/{vault_path}")
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn is_content_file_accepts_td() {
    assert!(is_content_file(Path::new("file.td")));
    assert!(is_content_file(Path::new("path/to/file.td")));
  }

  #[test]
  fn is_content_file_accepts_md() {
    assert!(is_content_file(Path::new("file.md")));
    assert!(is_content_file(Path::new("path/to/file.md")));
  }

  #[test]
  fn is_content_file_rejects_other() {
    assert!(!is_content_file(Path::new("file.txt")));
    assert!(!is_content_file(Path::new("file.yaml")));
    assert!(!is_content_file(Path::new("file.png")));
    assert!(!is_content_file(Path::new("file")));
  }

  #[test]
  fn strip_content_extension_strips_td() {
    assert_eq!(strip_content_extension("file.td"), "file");
    assert_eq!(strip_content_extension("path/to/file.td"), "path/to/file");
  }

  #[test]
  fn strip_content_extension_strips_md() {
    assert_eq!(strip_content_extension("file.md"), "file");
    assert_eq!(strip_content_extension("path/to/file.md"), "path/to/file");
  }

  #[test]
  fn strip_content_extension_preserves_other() {
    assert_eq!(strip_content_extension("file.txt"), "file.txt");
    assert_eq!(strip_content_extension("file"), "file");
  }

  // resolve_fref_path: absolute `/` paths are relative to vault_root, not filesystem root
  #[test]
  fn resolve_fref_absolute_path_nested_vault() {
    // vault lives at /project/vault, file is in a subdirectory
    let vault_root = Path::new("/project/vault");
    let source_file_dir = Path::new("/project/vault/articles/webrtc");
    let result = resolve_fref_path("/articles/intro.td", source_file_dir, vault_root);
    assert_eq!(
      result,
      Some(PathBuf::from("/project/vault/articles/intro.td"))
    );
  }

  #[test]
  fn resolve_fref_absolute_path_vault_at_project_root() {
    let vault_root = Path::new("/project");
    let source_file_dir = Path::new("/project/articles");
    let result = resolve_fref_path("/articles/intro.td", source_file_dir, vault_root);
    assert_eq!(result, Some(PathBuf::from("/project/articles/intro.td")));
  }

  #[test]
  fn resolve_fref_relative_dot_path_resolves_from_source_dir() {
    let vault_root = Path::new("/project/vault");
    let source_file_dir = Path::new("/project/vault/articles/webrtc");
    let result = resolve_fref_path("./peer.td", source_file_dir, vault_root);
    assert_eq!(
      result,
      Some(PathBuf::from("/project/vault/articles/webrtc/peer.td")),
    );
  }

  #[test]
  fn resolve_fref_relative_parent_path_resolves_from_source_dir() {
    let vault_root = Path::new("/project/vault");
    let source_file_dir = Path::new("/project/vault/articles/webrtc");
    let result = resolve_fref_path("../intro.td", source_file_dir, vault_root);
    assert_eq!(
      result,
      Some(PathBuf::from("/project/vault/articles/intro.td"))
    );
  }

  // resolve_md_link_path tests

  #[test]
  fn md_link_absolute_path_no_base() {
    let root = Path::new("/vault");
    let dir = Path::new("/vault/sub");
    assert_eq!(
      resolve_md_link_path("/alice.td", dir, root, "/"),
      PathBuf::from("/vault/alice.td")
    );
  }

  #[test]
  fn md_link_absolute_path_with_base_path() {
    let root = Path::new("/vault");
    let dir = Path::new("/vault/sub");
    assert_eq!(
      resolve_md_link_path("/docs/alice.td", dir, root, "/docs"),
      PathBuf::from("/vault/alice.td")
    );
  }

  #[test]
  fn md_link_absolute_path_base_path_no_leading_slash() {
    let root = Path::new("/vault");
    let dir = Path::new("/vault/sub");
    assert_eq!(
      resolve_md_link_path("/docs/alice.td", dir, root, "docs"),
      PathBuf::from("/vault/alice.td")
    );
  }

  #[test]
  fn md_link_absolute_path_base_path_trailing_slash() {
    let root = Path::new("/vault");
    let dir = Path::new("/vault/sub");
    assert_eq!(
      resolve_md_link_path("/docs/alice.td", dir, root, "/docs/"),
      PathBuf::from("/vault/alice.td")
    );
  }

  #[test]
  fn md_link_absolute_path_no_matching_base_path() {
    let root = Path::new("/vault");
    let dir = Path::new("/vault/sub");
    // base_path is /blog but URL starts with /articles - no stripping
    assert_eq!(
      resolve_md_link_path("/articles/alice.td", dir, root, "/blog"),
      PathBuf::from("/vault/articles/alice.td")
    );
  }

  #[test]
  fn md_link_relative_path() {
    let root = Path::new("/vault");
    let dir = Path::new("/vault/sub");
    assert_eq!(
      resolve_md_link_path("alice.td", dir, root, "/"),
      PathBuf::from("/vault/sub/alice.td")
    );
  }

  #[test]
  fn md_link_dotslash_relative() {
    let root = Path::new("/vault");
    let dir = Path::new("/vault/sub");
    assert_eq!(
      resolve_md_link_path("./alice.td", dir, root, "/"),
      PathBuf::from("/vault/sub/alice.td")
    );
  }

  #[test]
  fn md_link_parent_relative() {
    let root = Path::new("/vault");
    let dir = Path::new("/vault/sub/deep");
    assert_eq!(
      resolve_md_link_path("../alice.td", dir, root, "/"),
      PathBuf::from("/vault/sub/alice.td")
    );
  }
}
