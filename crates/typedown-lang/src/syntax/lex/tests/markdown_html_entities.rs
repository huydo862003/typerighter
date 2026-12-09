use super::lex_markdown;
use crate::syntax::syntax_kind::SyntaxKind;

/* valid HTML entities */

// named entity emits MdHtmlEntity
#[test]
fn markdown_html_entity_named_should_emit_md_html_entity() {
  let tokens = lex_markdown("&amp;");
  assert_eq!(tokens[0], (SyntaxKind::MdHtmlEntity, "&amp;".to_string()));
}

// decimal numeric entity emits MdHtmlEntity
#[test]
fn markdown_html_entity_decimal_should_emit_md_html_entity() {
  let tokens = lex_markdown("&#42;");
  assert_eq!(tokens[0], (SyntaxKind::MdHtmlEntity, "&#42;".to_string()));
}

// uppercase hex numeric entity emits MdHtmlEntity
#[test]
fn markdown_html_entity_hex_uppercase_should_emit_md_html_entity() {
  let tokens = lex_markdown("&#x2A;");
  assert_eq!(tokens[0], (SyntaxKind::MdHtmlEntity, "&#x2A;".to_string()));
}

// lowercase hex numeric entity emits MdHtmlEntity
#[test]
fn markdown_html_entity_hex_lowercase_should_emit_md_html_entity() {
  let tokens = lex_markdown("&#x2a;");
  assert_eq!(tokens[0], (SyntaxKind::MdHtmlEntity, "&#x2a;".to_string()));
}

/* invalid or incomplete entities */

// entity missing semicolon falls back to MdSymbol for & and plain Ident for the name
#[test]
fn markdown_html_entity_missing_semicolon_should_fall_back_to_symbol_and_ident() {
  let tokens = lex_markdown("&amp");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "&".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "amp".to_string()));
}

// bare ampersand emits MdSymbol
#[test]
fn markdown_bare_ampersand_should_emit_md_symbol() {
  let tokens = lex_markdown("&");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "&".to_string()));
}

// space inside entity name: & is MdSymbol, name is Ident
#[test]
fn markdown_html_entity_with_space_in_name_should_split_at_space() {
  let tokens = lex_markdown("&abc aa;");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "&".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "abc".to_string()));
}
