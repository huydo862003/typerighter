//! Shared utilities for HTML and markdown export

use std::path::Path;

use crate::db::utils::{is_external_url, normalize_joined_path, prepend_base_path};
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;

pub use crate::db::utils::is_callout;

pub use crate::db::utils::slugify;
pub use crate::db::utils::unslugify;

pub fn is_string_quoted(string: &str) -> bool {
  (string.starts_with('"') && string.ends_with('"'))
    || (string.starts_with('\'') && string.ends_with('\''))
}

pub fn html_escape(text: &str) -> String {
  let mut out = String::with_capacity(text.len());
  for ch in text.chars() {
    match ch {
      '<' => out.push_str("&lt;"),
      '>' => out.push_str("&gt;"),
      '&' => out.push_str("&amp;"),
      '"' => out.push_str("&quot;"),
      '\'' => out.push_str("&#39;"),
      _ => out.push(ch),
    }
  }
  out
}

pub fn strip_quotes(string: &str) -> &str {
  if (string.starts_with('"') && string.ends_with('"'))
    || (string.starts_with('\'') && string.ends_with('\''))
  {
    &string[1..string.len() - 1]
  } else {
    string
  }
}

// Resolve a URL found in page content to a site-absolute path:
// - External URLs and anchors pass through unchanged
// - Absolute paths get base_path prepended
// - Relative paths resolve from file_dir (with .. collapsing) then get base_path prepended
pub fn resolve_vault_url(url: &str, base_path: &str, file_dir: &Path) -> String {
  if is_external_url(url) || url.starts_with('#') {
    return url.to_string();
  }

  let relative = if url.starts_with('/') {
    url.trim_start_matches('/').to_string()
  } else {
    // normalize_joined_path returns a PathBuf; replace backslashes for Windows compatibility
    normalize_joined_path(file_dir, url)
      .to_string_lossy()
      .replace('\\', "/")
  };

  let relative = relative
    .strip_suffix(".td")
    .map(|stripped| stripped.to_string())
    .unwrap_or(relative);

  prepend_base_path(base_path, &relative)
}

pub fn extract_plain_text(node: &RedNode) -> String {
  let mut text = String::new();
  collect_plain_text(node, &mut text);
  // Collapse whitespace runs left by skipped nodes (e.g. interpolations)
  let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
  collapsed.trim().to_string()
}

fn collect_plain_text(node: &RedNode, buf: &mut String) {
  match node.kind() {
    // skip comments and raw interpolation expressions
    SyntaxKind::MdComment | SyntaxKind::InterpFragment => return,
    _ => {}
  }
  if let Some(token) = node.as_token() {
    let text = token.text_str().unwrap_or("");
    if !is_delimiter(text) {
      buf.push_str(text);
    }
  } else {
    for child in node.children() {
      collect_plain_text(&child, buf);
    }
  }
}

fn is_delimiter(text: &str) -> bool {
  matches!(
    text,
    "**" | "*" | "_" | "~~" | "==" | "%%" | "***" | "[" | "]" | "!"
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  /* slugify */

  // Spaces and uppercase are lowercased and hyphenated
  #[test]
  fn export_slugify_basic_should_lowercase_and_hyphenate() {
    assert_eq!(slugify("Hello World"), "hello-world");
    assert_eq!(slugify("  Foo  Bar  "), "foo-bar");
    assert_eq!(slugify("UPPER CASE"), "upper-case");
  }

  // Special characters are stripped and consecutive hyphens are collapsed
  #[test]
  fn export_slugify_special_chars_should_strip_and_collapse() {
    assert_eq!(slugify("Hello & World!"), "hello-world");
    assert_eq!(slugify("foo/bar"), "foo-bar");
  }

  /* html_escape */

  // HTML special characters are escaped to entities
  #[test]
  fn export_html_escape_basic_should_escape_special_chars() {
    assert_eq!(html_escape("<div>"), "&lt;div&gt;");
    assert_eq!(html_escape("a & b"), "a &amp; b");
    assert_eq!(html_escape("\"quoted\""), "&quot;quoted&quot;");
    assert_eq!(html_escape("it's"), "it&#39;s");
  }

  /* resolve_vault_url */

  // .td extension is stripped so browsers navigate instead of download
  #[test]
  fn export_resolve_vault_url_should_strip_td_extension() {
    assert_eq!(
      resolve_vault_url("page.td", "", Path::new("")),
      "/page",
      "relative .td link"
    );
    assert_eq!(
      resolve_vault_url("/page.td", "", Path::new("")),
      "/page",
      "absolute .td link"
    );
    assert_eq!(
      resolve_vault_url("sub/page.td", "", Path::new("")),
      "/sub/page",
      "nested relative .td link"
    );
  }

  /* is_external_url */

  // Protocol-prefixed and protocol-relative URLs are external
  #[test]
  fn export_external_url_detection_should_identify_by_protocol() {
    assert!(is_external_url("https://example.com"));
    assert!(is_external_url("http://example.com"));
    assert!(is_external_url("//cdn.example.com"));
    assert!(is_external_url("mailto:a@b.com"));
    assert!(!is_external_url("./page"));
    assert!(!is_external_url("/page"));
    assert!(!is_external_url("#anchor"));
  }
}
