//! YAML parsing for frontmatter (--- delimited) and bare documents (EOF terminated)

use crate::syntax::diagnostic::*;
use typedown_types::istr::IStr;
use typedown_types::scratch_arena::ScratchVec;
use typedown_types::stream::Utf8Stream;

use super::constants::*;
use super::ctx::ParseCtx;
use super::ctx::expr_ctx::ExprCtx;
use crate::syntax::green::{GreenNode, SyntaxToken};
use crate::syntax::lex::ctx::LexMode;
use crate::syntax::syntax_kind::SyntaxKind;

// Top-level YAML frontmatter parsing
impl<S: Utf8Stream> ParseCtx<S> {
  /* Top-level YAML frontmatter */

  pub(in crate::syntax::parse) fn parse_yaml_frontmatter(&mut self) -> GreenNode {
    debug_assert!(
      self.lex_ctx.mode() == LexMode::YamlFrontmatter,
      "[ParseCtx::parse_yaml_frontmatter] Lex mode must be YamlFrontmatter"
    );

    let children = self.children_arena.new_frame();

    // Check if the file starts with --- before lexing anything
    if !self.lex_ctx.has_frontmatter_start() {
      return self.emit_from(SyntaxKind::YamlFrontmatter, children);
    }

    // Consume opening ---
    self.advance_yaml(children, SKIP_INDENT);

    // Expect newline after opening ---
    self.expect_end_of_line(
      children,
      TdDiagnosticKind::UnexpectedTokensOnFrontmatterMarkerLine {}
        .into_error(self.offset(), self.offset()),
    );

    // Parse body
    let early_exit = self.parse_yaml_frontmatter_body(children);

    if let Some(ctx) = early_exit
      && ctx != ExprCtx::YamlFrontmatter
    {
      self.diagnostics.push(
        TdDiagnosticKind::UnexpectedTokensOnFrontmatterMarkerLine {}
          .into_error(self.offset(), self.offset()),
      );
    }

    // Consume closing ---
    // Require the indentation to be 0

    let start_offset = self.offset();
    self.consume_yaml_if(
      children,
      SKIP_NEWLINE | SKIP_WS | SKIP_INDENT,
      |token| {
        token.kind() == SyntaxKind::YamlOp && token.text() == Some(IStr::constant_triple_dash())
      },
      TdDiagnosticKind::MissingFrontmatterMarker {}.into_error(start_offset, start_offset),
    );

    // Expect newline after closing ---
    self.expect_end_of_line(
      children,
      TdDiagnosticKind::UnexpectedTokensOnFrontmatterMarkerLine {}
        .into_error(self.offset(), self.offset()),
    );

    self.emit_from(SyntaxKind::YamlFrontmatter, children)
  }

  /* YAML frontmatter body */
  // Expects --- delimiters, ends on --- or EOF
  pub(in crate::syntax::parse) fn parse_yaml_frontmatter_body(
    &mut self,
    children: ScratchVec,
  ) -> Option<ExprCtx> {
    self.expr_ctx_stack.enter(ExprCtx::YamlFrontmatter);

    let early_exit = if !self.should_end_yaml_frontmatter() {
      let frame = self.children_arena.new_frame();
      let (mapping, early_exit) = self.parse_block_mapping_lit(frame, 0);
      self.children_arena.push(children, mapping);
      early_exit
    } else {
      None
    };

    self.expr_ctx_stack.exit(ExprCtx::YamlFrontmatter);
    early_exit
  }

  // Bare YAML document, ends on EOF only
  pub(in crate::syntax::parse) fn parse_yaml_document_body(&mut self) -> GreenNode {
    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::YamlFrontmatter);

    if !self.should_end_yaml_document() {
      let frame = self.children_arena.new_frame();
      let (mapping, _) = self.parse_block_mapping_lit(frame, 0);
      self.children_arena.push(children, mapping);
    }

    self.expr_ctx_stack.exit(ExprCtx::YamlFrontmatter);

    self.emit_from(SyntaxKind::YamlFrontmatter, children)
  }
}

impl<S: Utf8Stream> ParseCtx<S> {
  /// Whether the token is EOF or a YamlIndent with less than the current block indent
  pub(in crate::syntax::parse) fn is_block_dedent(
    &self,
    token: &SyntaxToken,
    block_indent: usize,
  ) -> bool {
    match token.kind() {
      SyntaxKind::Eof => true,
      SyntaxKind::YamlIndent => token.chars().count() < block_indent,
      _ => false,
    }
  }

  /// YAML should end when encounter:
  /// - EOF
  /// - Triple dash at indent level 0
  fn should_end_yaml_frontmatter(&mut self) -> bool {
    let peek = self
      .lex_ctx
      .peek_yaml(SKIP_NEWLINE | SKIP_COMMENT | SKIP_WS | SKIP_INDENT);

    match peek.token.kind() {
      SyntaxKind::Eof => true,
      SyntaxKind::YamlOp if peek.token.text() == Some(IStr::constant_triple_dash()) => {
        peek.block_indent == 0
      }
      _ => false,
    }
  }

  // YAML document ends only on EOF (--- is valid content)
  fn should_end_yaml_document(&mut self) -> bool {
    let peek = self
      .lex_ctx
      .peek_yaml(SKIP_NEWLINE | SKIP_COMMENT | SKIP_WS | SKIP_INDENT);

    peek.token.kind() == SyntaxKind::Eof
  }
}
