use std::cell::RefCell;
use std::rc::Rc;

use typedown_types::string_stream::StringStream;

use crate::syntax::diagnostic::*;
use crate::syntax::green::cache::Cache;
use crate::syntax::lex::ctx::{LexCtx, LexMode};
use crate::syntax::syntax_kind::SyntaxKind;

mod markdown_code_blocks;
mod markdown_emoji;
mod markdown_html_entities;
mod markdown_math;
mod markdown_strings;
mod markdown_tokens;
mod yaml_strings;
mod yaml_tokens;

pub(super) fn lex_yaml(input: &str) -> Vec<(SyntaxKind, String)> {
  let stream = StringStream::new(input);
  let cache = Rc::new(RefCell::new(Cache::new()));
  let mut lexer = LexCtx::new(stream, cache);
  let mut tokens = vec![];
  loop {
    let result = lexer.lex();
    let kind = result.token.kind();
    let text: String = result.token.chars().collect();
    tokens.push((kind, text));
    if kind == SyntaxKind::Eof {
      break;
    }
  }
  assert!(tokens.len() >= 2, "should have at least YamlIndent + Eof");
  assert_eq!(
    tokens.last().unwrap().0,
    SyntaxKind::Eof,
    "last token should be Eof"
  );
  tokens
}

pub(super) fn lex_markdown(input: &str) -> Vec<(SyntaxKind, String)> {
  let (tokens, diagnostics) = lex_markdown_with_diagnostics(input);
  assert!(
    diagnostics.is_empty(),
    "valid markdown should produce zero lex diagnostics, got: {diagnostics:?}"
  );
  tokens
}

pub(super) fn lex_markdown_with_diagnostics(
  input: &str,
) -> (Vec<(SyntaxKind, String)>, Vec<TdDiagnostic>) {
  let stream = StringStream::new(input);
  let cache = Rc::new(RefCell::new(Cache::new()));
  let mut lexer = LexCtx::new(stream, cache);
  lexer.set_mode(LexMode::MarkdownBody);
  let mut tokens = vec![];
  let mut diagnostics = vec![];
  loop {
    let result = lexer.lex();
    let kind = result.token.kind();
    let text: String = result.token.chars().collect();
    if let Some(diagnostic) = result.diagnostic {
      diagnostics.push(diagnostic);
    }
    tokens.push((kind, text));
    if kind == SyntaxKind::Eof {
      break;
    }
  }
  (tokens, diagnostics)
}

/// Assert that the token sequence matches exactly (kind + text), including Eof.
pub(super) fn assert_tokens(actual: &[(SyntaxKind, String)], expected: &[(SyntaxKind, &str)]) {
  assert_eq!(
    actual.len(),
    expected.len(),
    "token count mismatch: expected {} tokens, got {}.
Expected: {:?}
Actual:   {:?}",
    expected.len(),
    actual.len(),
    expected,
    actual,
  );
  for (index, (actual_token, expected_token)) in actual.iter().zip(expected.iter()).enumerate() {
    assert_eq!(
      actual_token.0, expected_token.0,
      "token {index} kind mismatch: expected {:?}, got {:?}",
      expected_token.0, actual_token.0,
    );
    assert_eq!(
      actual_token.1, expected_token.1,
      "token {index} text mismatch: expected {:?}, got {:?}",
      expected_token.1, actual_token.1,
    );
  }
}
