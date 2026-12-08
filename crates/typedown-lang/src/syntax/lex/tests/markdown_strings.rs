use super::lex_markdown;
use crate::syntax::syntax_kind::SyntaxKind;

/* double-quoted strings */

// double-quoted string emits start, inner tokens, end
#[test]
fn markdown_dq_string_should_emit_start_content_end() {
  let tokens = lex_markdown("\"hello world\"");
  assert_eq!(tokens[0], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "hello".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::Ident, "world".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::DqStrEnd, "\"".to_string()));
}

// empty double-quoted string emits start and end only
#[test]
fn markdown_dq_string_empty_should_emit_start_end_only() {
  let tokens = lex_markdown("\"\"");
  assert_eq!(tokens[0], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::DqStrEnd, "\"".to_string()));
}

// symbols inside a double-quoted string lex as normal markdown tokens
#[test]
fn markdown_dq_string_with_symbols_should_emit_md_symbol_tokens() {
  let tokens = lex_markdown("\"**bold**\"");
  assert_eq!(tokens[0], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::MdSymbol, "**".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Ident, "bold".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::MdSymbol, "**".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::DqStrEnd, "\"".to_string()));
}

// interpolation inside a double-quoted string emits interp tokens
#[test]
fn markdown_dq_string_with_interp_should_emit_interp_tokens() {
  let tokens = lex_markdown("\"hello ${name}\"");
  assert_eq!(tokens[0], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "hello".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::InterpStart, "${".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::Ident, "name".to_string()));
  assert_eq!(tokens[5], (SyntaxKind::InterpEnd, "}".to_string()));
  assert_eq!(tokens[6], (SyntaxKind::DqStrEnd, "\"".to_string()));
}

/* single-quoted strings */

// single-quoted string emits start, inner tokens, end
#[test]
fn markdown_sq_string_should_emit_start_content_end() {
  let tokens = lex_markdown("'hello world'");
  assert_eq!(tokens[0], (SyntaxKind::SqStrStart, "'".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "hello".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::Ident, "world".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::SqStrEnd, "'".to_string()));
}
