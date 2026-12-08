use std::path::Path;

/// Normalize a path to use forward slashes, for cross-platform consistency
pub fn normalize_path(path: &Path) -> String {
  let mut result = String::new();
  for component in path.components() {
    if !result.is_empty() {
      result.push('/');
    }
    result.push_str(&component.as_os_str().to_string_lossy());
  }
  result
}
