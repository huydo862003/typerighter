use super::lex_markdown;
use crate::syntax::syntax_kind::SyntaxKind;

#[test]
fn md_html_entity_named() {
  let tokens = lex_markdown("&amp;");
  assert_eq!(tokens[0], (SyntaxKind::MdHtmlEntity, "&amp;".to_string()));
}
#[test]
fn md_html_entity_numeric_decimal() {
  let tokens = lex_markdown("&#42;");
  assert_eq!(tokens[0], (SyntaxKind::MdHtmlEntity, "&#42;".to_string()));
}
#[test]
fn md_html_entity_numeric_hex() {
  let tokens = lex_markdown("&#x2A;");
  assert_eq!(tokens[0], (SyntaxKind::MdHtmlEntity, "&#x2A;".to_string()));
}
#[test]
fn md_html_entity_numeric_hex_lowercase() {
  let tokens = lex_markdown("&#x2a;");
  assert_eq!(tokens[0], (SyntaxKind::MdHtmlEntity, "&#x2a;".to_string()));
}
#[test]
fn md_html_entity_invalid_no_semicolon() {
  // Missing semicolon: `&` falls back to MdSymbol, rest is plain tokens
  let tokens = lex_markdown("&amp");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "&".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "amp".to_string()));
}
#[test]
fn md_html_entity_bare_ampersand() {
  let tokens = lex_markdown("&");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "&".to_string()));
}
#[test]
fn md_html_entity_with_space() {
  // Space in entity name: `&` is MdSymbol, `abc` is Ident, space is Whitespace, rest is separate
  let tokens = lex_markdown("&abc aa;");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "&".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "abc".to_string()));
}
