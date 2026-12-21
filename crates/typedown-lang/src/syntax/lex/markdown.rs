use crate::syntax::diagnostic::*;
use typedown_types::stream::{Utf8Result, Utf8Stream};

use super::ctx::{InterpContext, LexCtx, LexResult};
use super::yaml::is_op_char;
use crate::syntax::green::token::SyntaxToken;
use crate::syntax::syntax_kind::SyntaxKind;

// Markdown body lexing
impl<S: Utf8Stream> LexCtx<S> {
  pub(in crate::syntax::lex) fn lex_markdown_body(&mut self) -> LexResult {
    // If inside a formula/string context, dispatch accordingly
    match self.markdown_lex_ctx.interp_stack.last() {
      Some(InterpContext::Interpolation)
      | Some(InterpContext::Brace)
      | Some(InterpContext::PropValue) => {
        return self.lex_markdown_formula();
      }
      Some(InterpContext::DqString) | Some(InterpContext::SqString) => {
        return self.lex_markdown_resume_string();
      }
      // MdDqString/MdSqString: content lexes as normal markdown tokens, fall through
      Some(InterpContext::MdDqString) | Some(InterpContext::MdSqString) | None => {}
    }

    let char = match self.peek() {
      Utf8Result::Char(char) => char,
      Utf8Result::Eof => return self.emit(SyntaxKind::Eof),
      Utf8Result::Invalid { .. } => {
        return self
          .try_consume_invalid_utf8()
          .unwrap_or_else(|| self.emit(SyntaxKind::Eof));
      }
    };

    match char {
      /* Newlines */
      '\n' | '\r' => {
        self.advance_avoid_invalid_utf8();
        if char == '\r' {
          self.consume_avoid_invalid_utf8('\n');
        }
        self.emit(SyntaxKind::Newline)
      }

      /* Whitespace */
      _ if char.is_whitespace() => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::Whitespace)
      }

      /* Dollar */
      '$' => self.lex_markdown_dollar(),

      /* Brackets and parens and braces */
      '[' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::LBracket)
      }
      ']' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::RBracket)
      }
      '(' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::LParen)
      }
      ')' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::RParen)
      }
      '{' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::LBrace)
      }
      '}' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::RBrace)
      }

      /* Code spans */
      '`' => self.lex_markdown_code(),

      /* Numbers */
      '0'..='9' => self.lex_markdown_number(),

      /* String delimiters (no interpolation in markdown) */
      '"' => {
        self.advance_avoid_invalid_utf8();
        match self.markdown_lex_ctx.interp_stack.last() {
          Some(InterpContext::MdDqString) => {
            self.markdown_lex_ctx.interp_stack.pop();
            self.emit(SyntaxKind::DqStrEnd)
          }
          _ => {
            self
              .markdown_lex_ctx
              .interp_stack
              .push(InterpContext::MdDqString);
            self.emit(SyntaxKind::DqStrStart)
          }
        }
      }
      '\'' => {
        self.advance_avoid_invalid_utf8();
        match self.markdown_lex_ctx.interp_stack.last() {
          Some(InterpContext::MdSqString) => {
            self.markdown_lex_ctx.interp_stack.pop();
            self.emit(SyntaxKind::SqStrEnd)
          }
          _ => {
            self
              .markdown_lex_ctx
              .interp_stack
              .push(InterpContext::MdSqString);
            self.emit(SyntaxKind::SqStrStart)
          }
        }
      }

      /* Emoji shortcodes - only if followed by an alphanumeric/underscore char */
      ':' if matches!(self.stream.peek_nth(1), Utf8Result::Char(next) if next.is_ascii_alphanumeric() || next == '_') => {
        self.lex_markdown_emoji()
      }

      /* HTML entities */
      '&' => self.lex_markdown_html_entity(),

      /* Backslash escapes */
      '\\' => {
        self.advance_avoid_invalid_utf8();
        match self.peek() {
          Utf8Result::Char(char) if is_md_escapable_char(char) => {
            self.advance_avoid_invalid_utf8();
            self.emit(SyntaxKind::MdText)
          }
          _ => self.emit(SyntaxKind::MdSymbol),
        }
      }

      /* Symbols */
      _ if is_md_symbol_char(char) => self.lex_markdown_symbol(),

      /* Everything else is text */
      _ => self.lex_markdown_text(),
    }
  }

  /// Enter formula-mode lexing for a prop value in a container heading
  #[inline(always)]
  pub(in crate::syntax) fn enter_prop_value_mode(&mut self) {
    self
      .markdown_lex_ctx
      .interp_stack
      .push(InterpContext::PropValue);
  }

  /// Exit formula-mode lexing after a prop value is fully parsed
  /// Pops any stray contexts (unclosed strings, braces) left by malformed values
  pub(in crate::syntax) fn exit_prop_value_mode(&mut self) {
    while !matches!(
      self.markdown_lex_ctx.interp_stack.last(),
      Some(InterpContext::PropValue) | None
    ) {
      self.markdown_lex_ctx.interp_stack.pop();
    }
    debug_assert!(
      matches!(
        self.markdown_lex_ctx.interp_stack.last(),
        Some(InterpContext::PropValue)
      ),
      "[LexCtx::exit_prop_value_mode] Expected PropValue on top of interp stack"
    );
    self.markdown_lex_ctx.interp_stack.pop();
  }

  /* Dollar */

  pub(in crate::syntax::lex) fn lex_markdown_dollar(&mut self) -> LexResult {
    // Count opening $ delimiters
    let mut fence_count = 0;
    while let Utf8Result::Char('$') = self.peek() {
      self.advance_avoid_invalid_utf8();
      fence_count += 1;
    }

    // Check for ${ (formula mode, only when exactly one $)
    if fence_count == 1 && self.consume_avoid_invalid_utf8('{') {
      self
        .markdown_lex_ctx
        .interp_stack
        .push(InterpContext::Interpolation);
      return self.emit(SyntaxKind::InterpStart);
    }

    // Check if content starts with a newline (block) or not (inline)
    let is_block = matches!(self.peek(), Utf8Result::Char('\n') | Utf8Result::Char('\r'));

    // Consume math content until matching fence count
    loop {
      match self.peek() {
        Utf8Result::Char('$') => {
          let mut count = 0;
          while let Utf8Result::Char('$') = self.peek() {
            self.advance_avoid_invalid_utf8();
            count += 1;
            if count == fence_count {
              break;
            }
          }
          if count == fence_count {
            let kind = if is_block {
              SyntaxKind::MathBlock
            } else {
              SyntaxKind::InlineMath
            };
            return self.emit(kind);
          }
          // Not enough $, they're part of the content
        }
        Utf8Result::Eof => {
          let start = self.stream.offset() - self.text_buffer.len();
          let end = self.stream.offset();
          return self.emit_with(
            SyntaxKind::Error,
            TdDiagnosticKind::UnterminatedMathBlock {}.into_error(start, end),
          );
        }
        Utf8Result::Char('\n') | Utf8Result::Char('\r') => {
          let start = self.stream.offset() - self.text_buffer.len();
          let end = self.stream.offset();
          if !is_block {
            return self.emit_with(
              SyntaxKind::Error,
              TdDiagnosticKind::UnterminatedMathBlock {}.into_error(start, end),
            );
          }
          self.advance_avoid_invalid_utf8();
        }
        _ => {
          self.advance_avoid_invalid_utf8();
        }
      }
    }
  }

  /* Emoji shortcodes */

  // Lex :name: where name is alphanumeric/underscore
  // On failure (no closing : or empty name), emit just `:` as MdSymbol and queue name as Ident
  pub(in crate::syntax::lex) fn lex_markdown_emoji(&mut self) -> LexResult {
    // Consume opening `:`
    self.advance_avoid_invalid_utf8();

    // Read name chars into a local buffer (not text_buffer) so we can roll back on failure
    let mut name = String::new();
    loop {
      match self.peek() {
        Utf8Result::Char(char) if char.is_ascii_alphanumeric() || char == '_' => {
          self.stream.advance();
          name.push(char);
        }
        _ => break,
      }
    }

    if !name.is_empty()
      && let Utf8Result::Char(':') = self.peek()
    {
      // Valid emoji shortcode: commit name + closing `:` into text_buffer and emit
      self.text_buffer.push_str(&name);
      self.advance_avoid_invalid_utf8();
      return self.emit(SyntaxKind::MdEmoji);
    }

    // Invalid shortcode: emit `:` as MdSymbol, queue name as MdText
    let colon_token = self.emit(SyntaxKind::MdSymbol);
    if !name.is_empty() {
      let text_token = SyntaxToken::new(
        &mut self.cache.borrow_mut(),
        SyntaxKind::MdText,
        name.as_bytes(),
      );
      self.pending_tokens.push(LexResult {
        token: text_token,
        diagnostic: None,
      });
    }
    colon_token
  }

  /* HTML entities */

  pub(in crate::syntax::lex) fn lex_markdown_html_entity(&mut self) -> LexResult {
    // Consume `&`
    self.advance_avoid_invalid_utf8();

    match self.peek() {
      // Numeric entity: &#digits; or &#xhex;
      Utf8Result::Char('#') => {
        self.advance_avoid_invalid_utf8();
        match self.peek() {
          Utf8Result::Char('x') | Utf8Result::Char('X') => {
            self.advance_avoid_invalid_utf8();
            let mut count = 0;
            while let Utf8Result::Char(char) = self.peek() {
              if char.is_ascii_hexdigit() {
                self.advance_avoid_invalid_utf8();
                count += 1;
              } else {
                break;
              }
            }
            if count > 0
              && let Utf8Result::Char(';') = self.peek()
            {
              self.advance_avoid_invalid_utf8();
              return self.emit(SyntaxKind::MdHtmlEntity);
            }
          }
          _ => {
            let mut count = 0;
            while let Utf8Result::Char(char) = self.peek() {
              if char.is_ascii_digit() {
                self.advance_avoid_invalid_utf8();
                count += 1;
              } else {
                break;
              }
            }
            if count > 0
              && let Utf8Result::Char(';') = self.peek()
            {
              self.advance_avoid_invalid_utf8();
              return self.emit(SyntaxKind::MdHtmlEntity);
            }
          }
        }
      }
      // Named entity: &name;
      // Advance name chars into a local buffer (not text_buffer) so that on failure we can emit just `&` as MdSymbol
      // The name chars get queued as a separate Ident
      Utf8Result::Char(char) if char.is_ascii_alphabetic() => {
        let mut name = String::new();
        loop {
          match self.peek() {
            Utf8Result::Char(char) if char.is_ascii_alphanumeric() => {
              self.stream.advance();
              name.push(char);
            }
            _ => break,
          }
        }
        if let Utf8Result::Char(';') = self.peek() {
          // Valid named entity: commit name + `;` into text_buffer and emit
          self.text_buffer.push_str(&name);
          self.advance_avoid_invalid_utf8(); // consume `;`
          return self.emit(SyntaxKind::MdHtmlEntity);
        }
        // Invalid entity (no `;`): emit `&` as MdSymbol, queue name as Ident
        let ampersand_token = self.emit(SyntaxKind::MdSymbol);
        if !name.is_empty() {
          let ident_token = SyntaxToken::new(
            &mut self.cache.borrow_mut(),
            SyntaxKind::Ident,
            name.as_bytes(),
          );
          self.pending_tokens.push(LexResult {
            token: ident_token,
            diagnostic: None,
          });
        }
        return ampersand_token;
      }
      _ => {}
    }

    // Not a valid entity: emit `&` as MdSymbol
    self.emit(SyntaxKind::MdSymbol)
  }

  /* Text */

  pub(in crate::syntax::lex) fn lex_markdown_text(&mut self) -> LexResult {
    let mut last = '\0';
    loop {
      match self.peek() {
        // Intraword underscore: a_b stays as one text token
        Utf8Result::Char('_') if last.is_alphanumeric() => {
          // Only absorb if followed by a word char (peek past the _)
          if matches!(self.stream.peek_nth(1), Utf8Result::Char(char) if char.is_alphanumeric()) {
            self.advance_avoid_invalid_utf8();
            last = '_';
          } else {
            break;
          }
        }
        Utf8Result::Char(char)
          if !char.is_whitespace()
            && char != '$'
            && char != '['
            && char != ']'
            && char != '('
            && char != ')'
            && char != '{'
            && char != '}'
            && char != '`'
            && char != '"'
            && char != '\''
            && char != '\\'
            && !is_md_symbol_char(char)
            && !char.is_ascii_digit() =>
        {
          self.advance_avoid_invalid_utf8();
          last = char;
        }
        _ => break,
      }
    }
    self.emit(SyntaxKind::Ident)
  }

  /* Symbols */

  pub(in crate::syntax::lex) fn lex_markdown_symbol(&mut self) -> LexResult {
    let first = match self.peek() {
      Utf8Result::Char(char) => char,
      _ => unreachable!(),
    };
    self.advance_avoid_invalid_utf8();
    // Consume consecutive runs of the same symbol character
    while let Utf8Result::Char(char) = self.peek() {
      if char == first {
        self.advance_avoid_invalid_utf8();
      } else {
        break;
      }
    }
    self.emit(SyntaxKind::MdSymbol)
  }

  /* Code spans */

  pub(in crate::syntax::lex) fn lex_markdown_code(&mut self) -> LexResult {
    // Count opening backticks
    let mut fence_count = 0;
    while let Utf8Result::Char('`') = self.peek() {
      self.advance_avoid_invalid_utf8();
      fence_count += 1;
    }

    // Consume language tag (alphanumeric chars, underscore, hyphen)
    while let Utf8Result::Char(char) = self.peek()
      && (char.is_alphanumeric() || char == '_' || char == '-')
    {
      self.advance_avoid_invalid_utf8();
    }

    // Consume optional code block props: {1,3 title="foo.ts" line-numbers}
    // Supports: line ranges (digits, commas, dashes), named props (key=value),
    // flag props (bare identifiers), and quoted string values
    let mut range_diagnostic: Option<TdDiagnostic> = None;
    if let Utf8Result::Char('{') = self.peek() {
      let range_start = self.stream.offset();
      self.advance_avoid_invalid_utf8();
      let mut closed = false;
      let mut content = String::new();

      loop {
        match self.peek() {
          Utf8Result::Char('}') => {
            self.advance_avoid_invalid_utf8();
            closed = true;
            break;
          }
          Utf8Result::Char('\n') | Utf8Result::Char('\r') | Utf8Result::Eof => {
            break;
          }
          Utf8Result::Char(char) => {
            content.push(char);
            self.advance_avoid_invalid_utf8();
          }
          Utf8Result::Invalid { .. } => {
            self.advance_avoid_invalid_utf8();
          }
        }
      }

      if !closed {
        range_diagnostic = Some(
          TdDiagnosticKind::InvalidCodeRangeIndicator {}
            .into_error(range_start, self.stream.offset()),
        );
      } else if let Some(diagnostic) = validate_code_block_props(&content, range_start + 1) {
        range_diagnostic = Some(diagnostic);
      }
    }

    // Consume trailing whitespace before newline
    while let Utf8Result::Char(char) = self.peek()
      && char.is_whitespace()
      && char != '\n'
      && char != '\r'
    {
      self.advance_avoid_invalid_utf8();
    }

    // Check if content starts with a newline (block) or not (inline)
    let is_block = matches!(self.peek(), Utf8Result::Char('\n') | Utf8Result::Char('\r'));

    // Consume content until matching fence count
    loop {
      match self.peek() {
        Utf8Result::Char('`') => {
          let mut count = 0;
          while let Utf8Result::Char('`') = self.peek() {
            self.advance_avoid_invalid_utf8();
            count += 1;
            if count == fence_count {
              break;
            }
          }
          if count == fence_count {
            let kind = if is_block {
              SyntaxKind::CodeBlock
            } else {
              SyntaxKind::InlineCode
            };
            // Range diagnostics only apply to code blocks, not inline code
            return match range_diagnostic {
              Some(diagnostic) if is_block => self.emit_with(kind, diagnostic),
              _ => self.emit(kind),
            };
          }
        }
        Utf8Result::Eof => {
          let start = self.stream.offset() - self.text_buffer.len();
          let end = self.stream.offset();
          return self.emit_with(
            SyntaxKind::Error,
            TdDiagnosticKind::UnterminatedCodeBlock {}.into_error(start, end),
          );
        }
        Utf8Result::Char('\n') | Utf8Result::Char('\r') => {
          let start = self.stream.offset() - self.text_buffer.len();
          let end = self.stream.offset();
          if !is_block {
            return self.emit_with(
              SyntaxKind::Error,
              TdDiagnosticKind::UnterminatedCodeBlock {}.into_error(start, end),
            );
          }
          self.advance_avoid_invalid_utf8();
        }
        _ => {
          self.advance_avoid_invalid_utf8();
        }
      }
    }
  }

  /* Numbers */

  pub(in crate::syntax::lex) fn lex_markdown_number(&mut self) -> LexResult {
    loop {
      match self.peek() {
        Utf8Result::Char(char) if char.is_ascii_digit() => {
          self.advance_avoid_invalid_utf8();
        }
        _ => break,
      }
    }
    self.emit(SyntaxKind::MdNumber)
  }

  /* Formula mode (inside ${...} in markdown) */

  pub(in crate::syntax::lex) fn lex_markdown_formula(&mut self) -> LexResult {
    if let Utf8Result::Eof = self.peek() {
      self.markdown_lex_ctx.interp_stack.pop();
      let offset = self.stream.offset();
      return self.emit_with(
        SyntaxKind::Error,
        TdDiagnosticKind::UnterminatedInterpolation {}.into_error(offset, offset),
      );
    }

    let char = match self.peek() {
      Utf8Result::Char(char) => char,
      _ => unreachable!(),
    };

    match char {
      '}' => {
        self.advance_avoid_invalid_utf8();
        match self.markdown_lex_ctx.interp_stack.last() {
          Some(InterpContext::Brace) => {
            self.markdown_lex_ctx.interp_stack.pop();
            self.emit(SyntaxKind::RBrace)
          }
          Some(InterpContext::Interpolation) => {
            self.markdown_lex_ctx.interp_stack.pop();
            self.emit(SyntaxKind::InterpEnd)
          }
          _ => self.emit(SyntaxKind::RBrace),
        }
      }
      '{' => {
        self.advance_avoid_invalid_utf8();
        self
          .markdown_lex_ctx
          .interp_stack
          .push(InterpContext::Brace);
        self.emit(SyntaxKind::LBrace)
      }
      '"' => {
        self.advance_avoid_invalid_utf8();
        self
          .markdown_lex_ctx
          .interp_stack
          .push(InterpContext::DqString);
        self.emit(SyntaxKind::DqStrStart)
      }
      '\'' => {
        self.advance_avoid_invalid_utf8();
        self
          .markdown_lex_ctx
          .interp_stack
          .push(InterpContext::SqString);
        self.emit(SyntaxKind::SqStrStart)
      }
      '\n' | '\r' => {
        self.advance_avoid_invalid_utf8();
        if char == '\r' {
          self.consume_avoid_invalid_utf8('\n');
        }
        self.emit(SyntaxKind::Newline)
      }
      _ if char.is_whitespace() => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::Whitespace)
      }
      '(' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::LParen)
      }
      ')' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::RParen)
      }
      '[' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::LBracket)
      }
      ']' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::RBracket)
      }
      ',' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::Comma)
      }
      '#' => self.lex_yaml_comment(),
      ':' => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::Colon)
      }
      '0'..='9' => self.lex_number(),
      _ if char.is_alphabetic() || char == '_' => self.lex_yaml_ident(),
      _ if is_op_char(char) => self.lex_yaml_op(),
      _ => {
        self.advance_avoid_invalid_utf8();
        self.emit(SyntaxKind::Error)
      }
    }
  }

  pub(in crate::syntax::lex) fn lex_markdown_resume_string(&mut self) -> LexResult {
    match self.markdown_lex_ctx.interp_stack.last() {
      Some(InterpContext::DqString) => {
        self.lex_markdown_string_content('"', SyntaxKind::DqStrContent, SyntaxKind::DqStrEnd)
      }
      Some(InterpContext::SqString) => {
        self.lex_markdown_string_content('\'', SyntaxKind::SqStrContent, SyntaxKind::SqStrEnd)
      }
      _ => panic!(
        "[LexCtx::lex_markdown_resume_string] Called without a string context on the interp stack"
      ),
    }
  }

  pub(in crate::syntax::lex) fn lex_markdown_string_content(
    &mut self,
    closing: char,
    content_kind: SyntaxKind,
    end_kind: SyntaxKind,
  ) -> LexResult {
    loop {
      match self.peek() {
        Utf8Result::Char(char) if char == closing => {
          if self.text_buffer.is_empty() {
            self.advance_avoid_invalid_utf8();
            self.markdown_lex_ctx.interp_stack.pop();
            return self.emit(end_kind);
          } else {
            let content = self.emit(content_kind);
            self.advance_avoid_invalid_utf8();
            self.markdown_lex_ctx.interp_stack.pop();
            let end = self.emit(end_kind);
            self.pending_tokens.push(end);
            return content;
          }
        }
        Utf8Result::Char('$') => {
          self.advance_avoid_invalid_utf8();
          match self.peek() {
            Utf8Result::Char('{') => {
              self.advance_avoid_invalid_utf8();
              let buffer_length = self.text_buffer.len();
              let string_text: String = self.text_buffer.drain(..buffer_length - 2).collect();
              self.text_buffer.clear();

              self
                .markdown_lex_ctx
                .interp_stack
                .push(InterpContext::Interpolation);

              let interp_start = LexResult {
                token: self
                  .cache
                  .borrow_mut()
                  .token(SyntaxKind::InterpStart, "${".as_bytes()),
                diagnostic: None,
              };

              if !string_text.is_empty() {
                let content = LexResult {
                  token: self
                    .cache
                    .borrow_mut()
                    .token(content_kind, string_text.as_bytes()),
                  diagnostic: None,
                };
                self.pending_tokens.push(interp_start);
                return content;
              } else {
                return interp_start;
              }
            }
            _ => {
              // Single $ inside string: inline math
              let buffer_length = self.text_buffer.len();
              let string_text: String = self.text_buffer.drain(..buffer_length - 1).collect();
              self.text_buffer.clear();

              let math_token = self.lex_inline_math_content();

              if !string_text.is_empty() {
                let content = LexResult {
                  token: self
                    .cache
                    .borrow_mut()
                    .token(content_kind, string_text.as_bytes()),
                  diagnostic: None,
                };
                self.pending_tokens.push(math_token);
                return content;
              } else {
                return math_token;
              }
            }
          }
        }
        Utf8Result::Char('\\') => {
          self.advance_avoid_invalid_utf8();
          match self.peek() {
            Utf8Result::Char('\n') | Utf8Result::Char('\r') | Utf8Result::Eof => {
              let start = self.stream.offset() - self.text_buffer.len();
              let end = self.stream.offset();
              self.markdown_lex_ctx.interp_stack.pop();
              return self.emit_with(
                SyntaxKind::Error,
                TdDiagnosticKind::UnterminatedString {}.into_error(start, end),
              );
            }
            _ => {
              self.advance_avoid_invalid_utf8();
            }
          }
        }
        Utf8Result::Char('\n') | Utf8Result::Char('\r') | Utf8Result::Eof => {
          let start = self.stream.offset() - self.text_buffer.len();
          let end = self.stream.offset();
          self.markdown_lex_ctx.interp_stack.pop();
          return self.emit_with(
            SyntaxKind::Error,
            TdDiagnosticKind::UnterminatedString {}.into_error(start, end),
          );
        }
        _ => {
          self.advance_avoid_invalid_utf8();
        }
      }
    }
  }
}

#[inline(always)]
fn is_md_symbol_char(char: char) -> bool {
  matches!(
    char,
    '#'
      | '!'
      | '*'
      | '_'
      | '~'
      | '^'
      | '-'
      | '>'
      | '<'
      | '|'
      | '@'
      | ':'
      | '&'
      | '/'
      | '='
      | '+'
      | '%'
      | '.'
  )
}

// Characters that can be escaped with a backslash in markdown
#[inline(always)]
fn is_md_escapable_char(char: char) -> bool {
  matches!(
    char,
    '\\'
      | '`'
      | '*'
      | '_'
      | '{'
      | '}'
      | '['
      | ']'
      | '('
      | ')'
      | '#'
      | '+'
      | '-'
      | '.'
      | '!'
      | '|'
      | '~'
      | '>'
      | '<'
      | ':'
      | '$'
  )
}

/// Known code block prop names
const KNOWN_CODE_PROPS: &[&str] = &["title", "line-numbers"];

/// Validate code block props content (the text between { and })
/// Returns a diagnostic if the content has invalid syntax or unknown prop names
fn validate_code_block_props(content: &str, offset: usize) -> Option<TdDiagnostic> {
  let trimmed = content.trim();
  if trimmed.is_empty() {
    return None;
  }

  let mut position = 0;
  let chars: Vec<char> = trimmed.chars().collect();

  while position < chars.len() {
    // Skip whitespace
    while position < chars.len() && chars[position] == ' ' {
      position += 1;
    }
    if position >= chars.len() {
      break;
    }

    // Line range: digit or digit-range or comma-separated
    if chars[position].is_ascii_digit() {
      while position < chars.len()
        && (chars[position].is_ascii_digit() || chars[position] == '-' || chars[position] == ',')
      {
        position += 1;
      }
      // Skip trailing space after range
      while position < chars.len() && chars[position] == ' ' {
        position += 1;
      }
      continue;
    }

    // Named prop or flag: identifier (letters, digits, hyphens, underscores)
    if chars[position].is_ascii_alphabetic() || chars[position] == '_' {
      let name_start = position;
      while position < chars.len()
        && (chars[position].is_ascii_alphanumeric()
          || chars[position] == '-'
          || chars[position] == '_')
      {
        position += 1;
      }
      let name: String = chars[name_start..position].iter().collect();

      // Check if it's a known prop
      if !KNOWN_CODE_PROPS.contains(&name.as_str()) {
        return Some(
          TdDiagnosticKind::InvalidCodeRangeIndicator {}
            .into_error(offset + name_start, offset + position),
        );
      }

      // Check for = (named prop with value)
      if position < chars.len() && chars[position] == '=' {
        position += 1; // skip =
        if position >= chars.len() {
          return Some(
            TdDiagnosticKind::InvalidCodeRangeIndicator {}
              .into_error(offset + position - 1, offset + position),
          );
        }
        // Quoted value
        if chars[position] == '"' || chars[position] == '\'' {
          let quote = chars[position];
          position += 1;
          while position < chars.len() && chars[position] != quote {
            position += 1;
          }
          if position < chars.len() {
            position += 1; // closing quote
          }
        } else {
          // Unquoted value: consume until space or end
          while position < chars.len() && chars[position] != ' ' && chars[position] != '}' {
            position += 1;
          }
        }
      }
      continue;
    }

    // Unknown character
    return Some(
      TdDiagnosticKind::InvalidCodeRangeIndicator {}
        .into_error(offset + position, offset + position + 1),
    );
  }

  None
}
