use super::lex_markdown;
use crate::syntax::syntax_kind::SyntaxKind;

#[test]
fn md_dq_string() {
  let tokens = lex_markdown("\"hello world\"");
  assert_eq!(tokens[0], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "hello".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::Ident, "world".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::DqStrEnd, "\"".to_string()));
}
#[test]
fn md_sq_string() {
  let tokens = lex_markdown("'hello world'");
  assert_eq!(tokens[0], (SyntaxKind::SqStrStart, "'".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "hello".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::Ident, "world".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::SqStrEnd, "'".to_string()));
}
#[test]
fn md_dq_string_with_symbols() {
  // Symbols inside a markdown string lex as normal markdown tokens
  let tokens = lex_markdown("\"**bold**\"");
  assert_eq!(tokens[0], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::MdSymbol, "**".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Ident, "bold".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::MdSymbol, "**".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::DqStrEnd, "\"".to_string()));
}
#[test]
fn md_dq_string_with_interpolation() {
  let tokens = lex_markdown("\"hello ${name}\"");
  assert_eq!(tokens[0], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "hello".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::InterpStart, "${".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::Ident, "name".to_string()));
  assert_eq!(tokens[5], (SyntaxKind::InterpEnd, "}".to_string()));
  assert_eq!(tokens[6], (SyntaxKind::DqStrEnd, "\"".to_string()));
}
#[test]
fn md_empty_dq_string() {
  let tokens = lex_markdown("\"\"");
  assert_eq!(tokens[0], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::DqStrEnd, "\"".to_string()));
}
