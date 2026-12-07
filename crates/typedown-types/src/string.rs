pub fn slugify(text: &str) -> String {
  text
    .to_lowercase()
    .chars()
    .map(|char| if char.is_alphanumeric() { char } else { '-' })
    .collect::<String>()
    .split('-')
    .filter(|segment| !segment.is_empty())
    .collect::<Vec<_>>()
    .join("-")
}

/// Split PascalCase into space-separated words
/// e.g. "PltConcept" -> "Plt Concept"
pub fn split_pascal_case(name: &str) -> String {
  let mut result = String::with_capacity(name.len() + 4);
  for (index, char) in name.chars().enumerate() {
    if index > 0 && char.is_uppercase() {
      result.push(' ');
    }
    result.push(char);
  }
  result
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn slugify_basic() {
    assert_eq!(slugify("Hello World"), "hello-world");
  }

  #[test]
  fn slugify_special_chars() {
    assert_eq!(
      slugify("Dependency Injection (DI)"),
      "dependency-injection-di"
    );
  }

  #[test]
  fn slugify_already_slug() {
    assert_eq!(slugify("my-file"), "my-file");
  }

  #[test]
  fn slugify_leading_trailing() {
    assert_eq!(slugify("  hello  "), "hello");
  }

  #[test]
  fn slugify_unicode() {
    assert_eq!(slugify("cafe au lait"), "cafe-au-lait");
  }

  #[test]
  fn split_pascal_case_simple() {
    assert_eq!(split_pascal_case("PltConcept"), "Plt Concept");
    assert_eq!(split_pascal_case("DistSysJourney"), "Dist Sys Journey");
    assert_eq!(split_pascal_case("Person"), "Person");
    assert_eq!(split_pascal_case("simple"), "simple");
    assert_eq!(split_pascal_case(""), "");
    assert_eq!(split_pascal_case("A"), "A");
    assert_eq!(split_pascal_case("ABC"), "A B C");
  }
}
