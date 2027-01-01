//! Parser methods for JS literal prop values in container blocks

use crate::syntax::diagnostic::*;
use crate::syntax::green::{GreenNode, SyntaxToken};
use crate::syntax::syntax_kind::SyntaxKind;
use typedown_types::istr::IStr;
use typedown_types::scratch_arena::ScratchVec;
use typedown_types::stream::Utf8Stream;

use super::super::constants::SKIP_NONE;
use super::super::ctx::ParseCtx;
use super::super::ctx::expr_ctx::ExprCtx;

impl<S: Utf8Stream> ParseCtx<S> {
  // Parse a JS literal value for container props
  // Allowed: number, string, true/false/null/undefined/NaN/Infinity, list, dict, unary minus
  pub(super) fn parse_js_prop_value(&mut self) -> GreenNode {
    let mode = self.lex_ctx.mode();
    let peek = self.lex_ctx.peek(SKIP_NONE, mode);

    match peek.token.kind() {
      SyntaxKind::Number | SyntaxKind::MdNumber => {
        let children = self.children_arena.new_frame();
        self.advance(children, SKIP_NONE, mode);
        self.emit_from(SyntaxKind::NumberLit, children)
      }
      SyntaxKind::DqStrStart | SyntaxKind::SqStrStart => {
        let closing = if peek.token.kind() == SyntaxKind::DqStrStart {
          SyntaxKind::DqStrEnd
        } else {
          SyntaxKind::SqStrEnd
        };
        let children = self.children_arena.new_frame();
        self.advance(children, SKIP_NONE, mode); // opening quote
        loop {
          let kind = self.lex_ctx.peek(SKIP_NONE, mode).token.kind();
          if kind == closing {
            self.advance(children, SKIP_NONE, mode);
            break;
          }
          if matches!(kind, SyntaxKind::Eof | SyntaxKind::Newline) {
            break;
          }
          self.advance(children, SKIP_NONE, mode);
        }
        self.emit_from(SyntaxKind::StringLit, children)
      }
      SyntaxKind::Ident if Self::is_js_keyword_literal(&peek.token) => {
        let children = self.children_arena.new_frame();
        self.advance(children, SKIP_NONE, mode);
        self.emit_from(SyntaxKind::IdentLit, children)
      }
      SyntaxKind::LBracket => self.parse_js_prop_list(),
      SyntaxKind::LBrace => self.parse_js_prop_dict(),
      // Unary minus
      _ if matches!(peek.token.kind(), SyntaxKind::MdSymbol | SyntaxKind::YamlOp)
        && peek.token.text().is_some_and(|text| text == "-") =>
      {
        let children = self.children_arena.new_frame();
        self.advance(children, SKIP_NONE, mode);
        let operand = self.parse_js_prop_value();
        self.children_arena.push(children, operand);
        self.emit_from(SyntaxKind::PrefixExpr, children)
      }
      _ => {
        self.diagnostics.push(
          TdDiagnosticKind::MissingContainerPropValueAfterEq {}
            .into_error(self.offset(), self.offset()),
        );
        self.emit(SyntaxKind::Error, &[])
      }
    }
  }

  // Parse a list literal in prop value context: [value, value, ...]
  fn parse_js_prop_list(&mut self) -> GreenNode {
    let mode = self.lex_ctx.mode();
    let children = self.children_arena.new_frame();
    self.expr_ctx_stack.enter(ExprCtx::List);

    // Consume `[`
    self.advance(children, SKIP_NONE, mode);

    loop {
      let peek = self.lex_ctx.peek(SKIP_NONE, mode);
      match peek.token.kind() {
        SyntaxKind::RBracket => {
          self.advance(children, SKIP_NONE, mode);
          break;
        }
        SyntaxKind::Eof | SyntaxKind::RBrace | SyntaxKind::Newline => break,
        SyntaxKind::Whitespace | SyntaxKind::Comma => {
          self.advance(children, SKIP_NONE, mode);
        }
        _ => {
          let item = self.parse_js_prop_value();
          if item.kind() == SyntaxKind::Error {
            self.synchronize_js_prop_list(children);
            break;
          }
          self.children_arena.push(children, item);
        }
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::List);
    self.emit_from(SyntaxKind::ListLit, children)
  }

  fn synchronize_js_prop_list(&mut self, children: ScratchVec) {
    let mode = self.lex_ctx.mode();
    let bad = self.children_arena.new_frame();
    loop {
      match self.lex_ctx.peek(SKIP_NONE, mode).token.kind() {
        SyntaxKind::RBracket
        | SyntaxKind::RBrace
        | SyntaxKind::Comma
        | SyntaxKind::Newline
        | SyntaxKind::Eof => break,
        _ => {
          self.advance(bad, SKIP_NONE, mode);
        }
      }
    }
    if !self.children_arena.slice(bad).is_empty() {
      let error_node = self.emit_from(SyntaxKind::Error, bad);
      self.children_arena.push(children, error_node);
    } else {
      self.children_arena.finish(bad);
    }
  }

  // Parse a dict literal in prop value context: {key: value, ...}
  fn parse_js_prop_dict(&mut self) -> GreenNode {
    let mode = self.lex_ctx.mode();
    let children = self.children_arena.new_frame();
    self.expr_ctx_stack.enter(ExprCtx::Dict);

    // Consume `{`
    self.advance(children, SKIP_NONE, mode);

    loop {
      let peek = self.lex_ctx.peek(SKIP_NONE, mode);
      match peek.token.kind() {
        SyntaxKind::RBrace => {
          self.advance(children, SKIP_NONE, mode);
          break;
        }
        SyntaxKind::Eof | SyntaxKind::Newline => break,
        SyntaxKind::Whitespace | SyntaxKind::Comma => {
          self.advance(children, SKIP_NONE, mode);
        }
        // Key: any ident or string or keyword literal, then colon, then value
        _ => {
          let is_ident = peek.token.kind() == SyntaxKind::Ident;
          let key = if is_ident {
            // Accept any identifier as a dict key
            let key_children = self.children_arena.new_frame();
            self.advance(key_children, SKIP_NONE, mode);
            self.emit_from(SyntaxKind::IdentLit, key_children)
          } else {
            self.parse_js_prop_value()
          };
          if key.kind() == SyntaxKind::Error {
            self.synchronize_js_prop_dict(children);
            break;
          }
          self.children_arena.push(children, key);
          // Colon
          let peek = self.lex_ctx.peek(SKIP_NONE, mode);
          if peek.token.kind() == SyntaxKind::Colon
            || (peek.token.kind() == SyntaxKind::MdSymbol
              && peek.token.text().is_some_and(|text| text == ":"))
          {
            self.advance(children, SKIP_NONE, mode);
            // Skip whitespace after colon
            while self.lex_ctx.peek(SKIP_NONE, mode).token.kind() == SyntaxKind::Whitespace {
              self.advance(children, SKIP_NONE, mode);
            }
            let value = self.parse_js_prop_value();
            if value.kind() == SyntaxKind::Error {
              self.synchronize_js_prop_dict(children);
              break;
            }
            self.children_arena.push(children, value);
          } else {
            // No colon found: synchronize to avoid looping on the same token
            self.synchronize_js_prop_dict(children);
            break;
          }
        }
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::Dict);
    self.emit_from(SyntaxKind::DictLit, children)
  }

  fn synchronize_js_prop_dict(&mut self, children: ScratchVec) {
    let mode = self.lex_ctx.mode();
    let bad = self.children_arena.new_frame();
    loop {
      match self.lex_ctx.peek(SKIP_NONE, mode).token.kind() {
        SyntaxKind::RBrace | SyntaxKind::Comma | SyntaxKind::Newline | SyntaxKind::Eof => break,
        _ => {
          self.advance(bad, SKIP_NONE, mode);
        }
      }
    }
    if !self.children_arena.slice(bad).is_empty() {
      let error_node = self.emit_from(SyntaxKind::Error, bad);
      self.children_arena.push(children, error_node);
    } else {
      self.children_arena.finish(bad);
    }
  }

  #[inline(always)]
  fn is_js_keyword_literal(token: &SyntaxToken) -> bool {
    let Some(text) = token.text() else {
      return false;
    };
    text == IStr::constant_kw_true()
      || text == IStr::constant_kw_false()
      || text == IStr::constant_kw_null()
      || text == IStr::constant_kw_undefined()
      || text == IStr::constant_kw_nan()
      || text == IStr::constant_kw_infinity()
  }
}
