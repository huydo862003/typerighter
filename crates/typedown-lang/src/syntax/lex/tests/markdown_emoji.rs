use super::lex_markdown;
use crate::syntax::syntax_kind::SyntaxKind;

/* valid emoji shortcodes */

// simple emoji emits MdEmoji
#[test]
fn emoji_simple_should_emit_md_emoji() {
  let tokens = lex_markdown(":rocket:");
  assert_eq!(tokens[0], (SyntaxKind::MdEmoji, ":rocket:".to_string()));
}

// emoji with underscores
#[test]
fn emoji_with_underscore_should_emit_md_emoji() {
  let tokens = lex_markdown(":thumbs_up:");
  assert_eq!(tokens[0], (SyntaxKind::MdEmoji, ":thumbs_up:".to_string()));
}

// emoji with numbers
#[test]
fn emoji_with_numbers_should_emit_md_emoji() {
  let tokens = lex_markdown(":gamepad2:");
  assert_eq!(tokens[0], (SyntaxKind::MdEmoji, ":gamepad2:".to_string()));
}

// emoji surrounded by text
#[test]
fn emoji_in_text_should_emit_text_emoji_text() {
  let tokens = lex_markdown("hello :rocket: world");
  assert_eq!(tokens[0], (SyntaxKind::Ident, "hello".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::MdEmoji, ":rocket:".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::Ident, "world".to_string()));
}

/* invalid emoji shortcodes */

// missing closing colon falls back to MdSymbol + MdText
#[test]
fn emoji_missing_closing_colon_should_fall_back_to_symbol_and_text() {
  let tokens = lex_markdown(":rocket");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, ":".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::MdText, "rocket".to_string()));
}

// empty name (double colon) falls back to two MdSymbols
#[test]
fn emoji_empty_name_should_fall_back_to_symbols() {
  let tokens = lex_markdown("::");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "::".to_string()));
}

// triple colon (container block) stays as MdSymbol
#[test]
fn emoji_triple_colon_should_stay_as_symbol() {
  let tokens = lex_markdown(":::");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, ":::".to_string()));
}

// colon followed by space is just a symbol
#[test]
fn emoji_colon_space_should_be_symbol() {
  let tokens = lex_markdown(": text");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, ":".to_string()));
}

// name with invalid chars (hyphen) falls back
#[test]
fn emoji_name_with_hyphen_should_fall_back() {
  let tokens = lex_markdown(":some-name:");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, ":".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::MdText, "some".to_string()));
}
