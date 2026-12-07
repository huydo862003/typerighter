use std::fmt::Write;

pub use typedown_types::string::slugify;

pub fn percent_encode(input: &str) -> String {
  let mut out = String::with_capacity(input.len() * 3);
  for byte in input.bytes() {
    match byte {
      b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
        out.push(byte as char);
      }
      _ => {
        let _ = write!(out, "%{byte:02X}");
      }
    }
  }
  out
}

// Convert a kebab-case string to PascalCase
// e.g. "video-embed" -> "VideoEmbed", "chart" -> "Chart"
pub fn kebab_to_pascal(name: &str) -> String {
  name
    .split('-')
    .map(|segment| {
      let mut chars = segment.chars();
      match chars.next() {
        Some(first) => {
          let upper: String = first.to_uppercase().collect();
          upper + chars.as_str()
        }
        None => String::new(),
      }
    })
    .collect()
}

pub fn pascal_to_kebab(name: &str) -> String {
  let mut result = String::new();
  for char in name.chars() {
    if char.is_uppercase() && !result.is_empty() {
      result.push('-');
    }
    result.push(char.to_lowercase().next().unwrap_or(char));
  }
  result
}

/// Convert kebab-case to camelCase: `col-span` -> `colSpan`
pub fn kebab_to_camel(name: &str) -> String {
  let mut parts = name.split('-');
  let first = parts.next().unwrap_or("");
  let rest: String = parts
    .map(|segment| {
      let mut chars = segment.chars();
      match chars.next() {
        Some(first) => {
          let upper: String = first.to_uppercase().collect();
          upper + chars.as_str()
        }
        None => String::new(),
      }
    })
    .collect();
  format!("{first}{rest}")
}

// Convert a snake_case string to kebab-case
// e.g. "layout_top" -> "layout-top"
pub fn snake_to_kebab(name: &str) -> String {
  name.replace('_', "-")
}

// Strip numeric prefix (e.g. "01-") and capitalize first word
pub fn unslugify(slug: &str) -> String {
  let rest = slug
    .strip_prefix(|char: char| char.is_ascii_digit())
    .and_then(|rest| {
      rest.strip_prefix(|char: char| char.is_ascii_digit() || char == '-' || char == '_')
    })
    .map(|rest| {
      rest.trim_start_matches(|char: char| char.is_ascii_digit() || char == '-' || char == '_')
    })
    .unwrap_or(slug);

  let words: Vec<&str> = rest.split(['-', '_']).collect();
  let mut result = String::new();

  for (index, word) in words.iter().enumerate() {
    if index > 0 {
      result.push(' ');
    }
    if index == 0 && !word.is_empty() {
      let mut chars = word.chars();
      if let Some(first) = chars.next() {
        result.push(first.to_uppercase().next().unwrap_or(first));
        result.extend(chars);
      }
    } else {
      result.push_str(word);
    }
  }

  result
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn kebab_to_pascal_converts_hyphenated() {
    assert_eq!(kebab_to_pascal("video-embed"), "VideoEmbed");
    assert_eq!(kebab_to_pascal("chart"), "Chart");
    assert_eq!(kebab_to_pascal("my-custom-chart"), "MyCustomChart");
  }

  #[test]
  fn kebab_to_pascal_preserves_pascal() {
    assert_eq!(kebab_to_pascal("Chart"), "Chart");
    assert_eq!(kebab_to_pascal("VideoEmbed"), "VideoEmbed");
  }

  #[test]
  fn snake_to_kebab_converts() {
    assert_eq!(snake_to_kebab("layout_top"), "layout-top");
    assert_eq!(snake_to_kebab("doc_content_after"), "doc-content-after");
    assert_eq!(snake_to_kebab("sidebar"), "sidebar");
  }
}
