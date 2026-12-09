use std::cell::RefCell;
use std::rc::Rc;

use typedown_types::file_stream::FileStream;

use super::lex_markdown;
use crate::syntax::green::cache::Cache;
use crate::syntax::lex::ctx::{LexCtx, LexMode};
use crate::syntax::syntax_kind::SyntaxKind;

/* basic tokens */

// plain word emits Ident
#[test]
fn markdown_text_should_emit_ident() {
  let tokens = lex_markdown("hello");
  assert_eq!(tokens[0], (SyntaxKind::Ident, "hello".to_string()));
}

// ## emits a single MdSymbol token
#[test]
fn markdown_hash_should_emit_md_symbol() {
  let tokens = lex_markdown("##");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "##".to_string()));
}

// ** emits a single MdSymbol token
#[test]
fn markdown_bold_marker_should_emit_md_symbol() {
  let tokens = lex_markdown("**");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "**".to_string()));
}

// integer literal emits MdNumber
#[test]
fn markdown_integer_should_emit_md_number() {
  let tokens = lex_markdown("42");
  assert_eq!(tokens.len(), 2); // MdNumber + Eof
  assert_eq!(tokens[0], (SyntaxKind::MdNumber, "42".to_string()));
}

// newline emits Newline
#[test]
fn markdown_lf_should_emit_newline() {
  let tokens = lex_markdown("\n");
  assert_eq!(tokens[0], (SyntaxKind::Newline, "\n".to_string()));
}

// space emits Whitespace
#[test]
fn markdown_space_should_emit_whitespace() {
  let tokens = lex_markdown(" ");
  assert_eq!(tokens[0], (SyntaxKind::Whitespace, " ".to_string()));
}

/* bracket and link tokens */

// [link](url) emits bracket, ident, and paren tokens in order
#[test]
fn markdown_link_should_emit_bracket_ident_paren_sequence() {
  let tokens = lex_markdown("[link](url)");
  assert_eq!(tokens[0], (SyntaxKind::LBracket, "[".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "link".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::RBracket, "]".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::LParen, "(".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::Ident, "url".to_string()));
  assert_eq!(tokens[5], (SyntaxKind::RParen, ")".to_string()));
}

/* interpolation */

// ${name} emits InterpStart, Ident, InterpEnd
#[test]
fn markdown_interp_should_emit_interp_start_ident_end() {
  let tokens = lex_markdown("${name}");
  assert_eq!(tokens[0], (SyntaxKind::InterpStart, "${".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "name".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::InterpEnd, "}".to_string()));
}

/* inline code */

// backtick-delimited text emits InlineCode as a single token
#[test]
fn markdown_inline_code_should_emit_inline_code() {
  let tokens = lex_markdown("`code`");
  assert_eq!(tokens[0], (SyntaxKind::InlineCode, "`code`".to_string()));
}

/* underscore handling */

// underscore surrounded by word chars is absorbed into the Ident
#[test]
fn markdown_intraword_underscore_should_be_part_of_ident() {
  let tokens = lex_markdown("a_b");
  assert_eq!(tokens[0], (SyntaxKind::Ident, "a_b".to_string()));
}

// multiple intraword underscores are absorbed into the Ident
#[test]
fn markdown_multiple_intraword_underscores_should_be_part_of_ident() {
  let tokens = lex_markdown("a_b_c");
  assert_eq!(tokens[0], (SyntaxKind::Ident, "a_b_c".to_string()));
}

// leading underscore before a word is emitted as MdSymbol
#[test]
fn markdown_leading_underscore_should_emit_md_symbol() {
  let tokens = lex_markdown("_italic_");
  assert_eq!(tokens[0], (SyntaxKind::MdSymbol, "_".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "italic".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::MdSymbol, "_".to_string()));
}

// trailing underscore after a word (before space) is emitted as MdSymbol
#[test]
fn markdown_trailing_underscore_should_emit_md_symbol() {
  let tokens = lex_markdown("word_ ");
  assert_eq!(tokens[0], (SyntaxKind::Ident, "word".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::MdSymbol, "_".to_string()));
}

// underscore after space (start of word) is emitted as MdSymbol
#[test]
fn markdown_underscore_after_space_should_emit_md_symbol() {
  let tokens = lex_markdown(" _word");
  assert_eq!(tokens[0], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::MdSymbol, "_".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Ident, "word".to_string()));
}

/* FileStream integration */

// lexer using FileStream reaches Eof without hanging
#[test]
fn markdown_file_stream_should_terminate_at_eof() {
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
