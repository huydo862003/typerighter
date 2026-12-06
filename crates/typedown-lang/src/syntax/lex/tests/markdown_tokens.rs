use std::cell::RefCell;
use std::rc::Rc;

use typedown_types::file_stream::FileStream;

use super::lex_markdown;
use crate::syntax::green::cache::Cache;
use crate::syntax::lex::ctx::{LexCtx, LexMode};
use crate::syntax::syntax_kind::SyntaxKind;

#[test]
fn md_text() {
  let tokens = lex_markdown("hello");
  assert_eq!(tokens[0], (SyntaxKind::Ident, "hello".to_string()));
}
#[test]
fn md_symbol_hash() {
  let tokens = lex_markdown("##");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "##".to_string()));
}
#[test]
fn md_symbol_bold() {
  let tokens = lex_markdown("**");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "**".to_string()));
}
#[test]
fn md_brackets() {
  let tokens = lex_markdown("[link](url)");
  assert_eq!(tokens[0], (SyntaxKind::LBracket, "[".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "link".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::RBracket, "]".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::LParen, "(".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::Ident, "url".to_string()));
  assert_eq!(tokens[5], (SyntaxKind::RParen, ")".to_string()));
}
#[test]
fn md_formula() {
  let tokens = lex_markdown("${name}");
  assert_eq!(tokens[0], (SyntaxKind::InterpStart, "${".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "name".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::InterpEnd, "}".to_string()));
}
#[test]
fn md_inline_code() {
  let tokens = lex_markdown("`code`");
  assert_eq!(tokens[0], (SyntaxKind::InlineCode, "`code`".to_string()));
}
#[test]
fn md_newline() {
  let tokens = lex_markdown("\n");
  assert_eq!(tokens[0], (SyntaxKind::Newline, "\n".to_string()));
}
#[test]
fn md_whitespace() {
  let tokens = lex_markdown(" ");
  assert_eq!(tokens[0], (SyntaxKind::Whitespace, " ".to_string()));
}
#[test]
fn md_number() {
  let tokens = lex_markdown("42");
  assert_eq!(tokens.len(), 2); // Number + Eof
  assert_eq!(tokens[0], (SyntaxKind::MdNumber, "42".to_string()));
}
#[test]
fn file_stream_lookahead_eof() {
  let input = "# Heading
Some content";
  let stream = FileStream::new(input.as_bytes());
  let cache = Rc::new(RefCell::new(Cache::new()));
  let mut lexer = LexCtx::new(stream, cache);
  assert!(!lexer.has_frontmatter_start());
  lexer.set_mode(LexMode::MarkdownBody);
  let mut tokens = vec![];
  loop {
    let result = lexer.lex();
    let kind = result.token.kind();
    tokens.push(kind);
    if kind == SyntaxKind::Eof {
      break;
    }
  }
  assert_eq!(tokens.last(), Some(&SyntaxKind::Eof));
}
#[test]
fn intraword_underscore_single() {
  let tokens = lex_markdown("a_b");
  assert_eq!(tokens[0], (SyntaxKind::Ident, "a_b".to_string()));
}
#[test]
fn intraword_underscore_multiple() {
  let tokens = lex_markdown("a_b_c");
  assert_eq!(tokens[0], (SyntaxKind::Ident, "a_b_c".to_string()));
}
#[test]
fn underscore_italic_not_intraword() {
  let tokens = lex_markdown("_italic_");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "_".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "italic".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::MdSymbol, "_".to_string()));
}
#[test]
fn underscore_at_word_end_is_symbol() {
  // word_ should leave _ as a symbol (potential closing italic)
  let tokens = lex_markdown("word_ ");
  assert_eq!(tokens[0], (SyntaxKind::Ident, "word".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::MdSymbol, "_".to_string()));
}
#[test]
fn underscore_start_of_word_is_symbol() {
  let tokens = lex_markdown(" _word");
  assert_eq!(tokens[0], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::MdSymbol, "_".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Ident, "word".to_string()));
}
