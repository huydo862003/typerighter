use super::{assert_tokens, lex_yaml};
use crate::syntax::syntax_kind::SyntaxKind;

/* double-quoted strings */

// basic double-quoted string emits start, content, end tokens
#[test]
fn yaml_dq_string_should_emit_start_content_end() {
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

// empty double-quoted string emits start and end with no content token
#[test]
fn yaml_dq_string_empty_should_emit_start_end_only() {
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

// backslash-escaped quote inside double-quoted string is included in content
#[test]
fn yaml_dq_string_with_escape_should_include_escape_in_content() {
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

// newline before closing quote produces Error token
#[test]
fn yaml_dq_string_unterminated_should_emit_error() {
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

/* single-quoted strings */

// basic single-quoted string emits start, content, end tokens
#[test]
fn yaml_sq_string_should_emit_start_content_end() {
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

// backslash escape inside single-quoted string is included in content
#[test]
fn yaml_sq_string_backslash_escape_should_include_escape_in_content() {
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
fn yaml_sq_string_doubled_quote_should_split_into_two_strings() {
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

/* interpolation inside strings */

// ${name} inside a double-quoted string emits interp tokens
#[test]
fn yaml_dq_string_with_interp_should_emit_interp_tokens() {
  let tokens = lex_yaml("\"hello ${name}\"");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::DqStrContent, "hello ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::InterpStart, "${".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::Ident, "name".to_string()));
  assert_eq!(tokens[5], (SyntaxKind::InterpEnd, "}".to_string()));
  assert_eq!(tokens[6], (SyntaxKind::DqStrEnd, "\"".to_string()));
}

/* inline math inside strings */

// inline math in a double-quoted string emits InlineMath token
#[test]
fn yaml_dq_string_with_inline_math_should_emit_inline_math() {
  let tokens = lex_yaml("\"$E = mc^2$\"");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(
    tokens[2],
    (SyntaxKind::InlineMath, "$E = mc^2$".to_string())
  );
  assert_eq!(tokens[3], (SyntaxKind::DqStrEnd, "\"".to_string()));
}

// inline math in a single-quoted string emits InlineMath token
#[test]
fn yaml_sq_string_with_inline_math_should_emit_inline_math() {
  let tokens = lex_yaml("'$E = mc^2$'");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::SqStrStart, "'".to_string()));
  assert_eq!(
    tokens[2],
    (SyntaxKind::InlineMath, "$E = mc^2$".to_string())
  );
  assert_eq!(tokens[3], (SyntaxKind::SqStrEnd, "'".to_string()));
}

// text before inline math in a double-quoted string emits content then InlineMath
#[test]
fn yaml_dq_string_with_text_then_inline_math_should_emit_content_then_inline_math() {
  let tokens = lex_yaml("\"value: $x^2$\"");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::DqStrContent, "value: ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::InlineMath, "$x^2$".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::DqStrEnd, "\"".to_string()));
}
