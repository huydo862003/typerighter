use super::{assert_tokens, lex_yaml};
use crate::syntax::syntax_kind::SyntaxKind;

#[test]
fn yaml_dq_string() {
  let tokens = lex_yaml("\"hello\"");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::DqStrStart, "\""),
      (SyntaxKind::DqStrContent, "hello"),
      (SyntaxKind::DqStrEnd, "\""),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_sq_string() {
  let tokens = lex_yaml("'hello'");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::SqStrStart, "'"),
      (SyntaxKind::SqStrContent, "hello"),
      (SyntaxKind::SqStrEnd, "'"),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_sq_string_backslash_escape() {
  let tokens = lex_yaml(r"'it\'s'");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::SqStrStart, "'"),
      (SyntaxKind::SqStrContent, r"it\'s"),
      (SyntaxKind::SqStrEnd, "'"),
      (SyntaxKind::Eof, ""),
    ],
  );
}
// 'What''s' (YAML-standard '' escape) is lexed as two strings, truncating the value
#[test]
fn yaml_sq_string_double_quote_splits_into_two() {
  let tokens = lex_yaml("'What''s'");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::SqStrStart, "'"),
      (SyntaxKind::SqStrContent, "What"),
      (SyntaxKind::SqStrEnd, "'"),
      (SyntaxKind::SqStrStart, "'"),
      (SyntaxKind::SqStrContent, "s"),
      (SyntaxKind::SqStrEnd, "'"),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_empty_string() {
  let tokens = lex_yaml("\"\"");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::DqStrStart, "\""),
      (SyntaxKind::DqStrEnd, "\""),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_string_with_escape() {
  let tokens = lex_yaml("\"he\\\"llo\"");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::DqStrStart, "\""),
      (SyntaxKind::DqStrContent, "he\\\"llo"),
      (SyntaxKind::DqStrEnd, "\""),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_unterminated_string() {
  let tokens = lex_yaml(
    r#""hello
"#,
  );
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[2].0, SyntaxKind::Error);
  assert_eq!(
    tokens.last().unwrap().0,
    SyntaxKind::Eof,
    "should end with Eof"
  );
}
#[test]
fn yaml_interp_in_string() {
  let tokens = lex_yaml("\"hello ${name}\"");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::DqStrContent, "hello ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::InterpStart, "${".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::Ident, "name".to_string()));
  assert_eq!(tokens[5], (SyntaxKind::InterpEnd, "}".to_string()));
  assert_eq!(tokens[6], (SyntaxKind::DqStrEnd, "\"".to_string()));
}
#[test]
fn yaml_inline_math_in_dq_string() {
  let tokens = lex_yaml("\"$E = mc^2$\"");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(
    tokens[2],
    (SyntaxKind::InlineMath, "$E = mc^2$".to_string())
  );
  assert_eq!(tokens[3], (SyntaxKind::DqStrEnd, "\"".to_string()));
}
#[test]
fn yaml_inline_math_in_sq_string() {
  let tokens = lex_yaml("'$E = mc^2$'");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::SqStrStart, "'".to_string()));
  assert_eq!(
    tokens[2],
    (SyntaxKind::InlineMath, "$E = mc^2$".to_string())
  );
  assert_eq!(tokens[3], (SyntaxKind::SqStrEnd, "'".to_string()));
}
#[test]
fn yaml_inline_math_with_text_prefix() {
  let tokens = lex_yaml("\"value: $x^2$\"");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::DqStrContent, "value: ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::InlineMath, "$x^2$".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::DqStrEnd, "\"".to_string()));
}
