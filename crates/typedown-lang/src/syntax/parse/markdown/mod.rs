//! Markdown body parsing

mod prop;

use crate::syntax::diagnostic::*;
use crate::syntax::syntax_kind::SyntaxKind;
use typedown_types::istr::IStr;
use typedown_types::scratch_arena::ScratchVec;
use typedown_types::stream::Utf8Stream;

use super::ctx::ParseCtx;
use super::ctx::expr_ctx::ExprCtx;
use crate::syntax::green::{GreenNode, SyntaxToken};
use crate::syntax::lex::ctx::LexMode;
use crate::syntax::parse::constants::{SKIP_NONE, SKIP_WCN, SKIP_WS};

const MD_PREFIX_EXACT: usize = 0;
// Trailing whitespace prefix tokens are optional at end of line
const MD_PREFIX_LAX: usize = 1 << 0;

// Markdown body parsing
// We distinguish between block elements and inline elements
// Inline elements (like links) must always be nested in a block element, such as paragraphs
impl<S: Utf8Stream> ParseCtx<S> {
  pub(in crate::syntax::parse) fn parse_markdown_body(&mut self) -> GreenNode {
    debug_assert!(
      self.lex_ctx.mode() == LexMode::MarkdownBody,
      "[ParseCtx::parse_markdown_body] Lex mode must be MarkdownBody"
    );
    let children = self.children_arena.new_frame();
    self.expr_ctx_stack.enter(ExprCtx::MarkdownBody);

    loop {
      // Skip blank lines
      while self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Newline {
        self.advance_md(children, SKIP_NONE);
      }

      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Eof {
        break;
      }

      let (block, early_exit) = self.parse_md_block_element(0);
      self.children_arena.push(children, block);

      if early_exit == Some(ExprCtx::MarkdownBody) {
        // Consume erroneous tokens until EOF
        let error_children = self.children_arena.new_frame();
        loop {
          let next = self.lex_ctx.peek_md(SKIP_NONE);
          if next.token.kind() == SyntaxKind::Eof {
            break;
          }
          self.advance_md(error_children, SKIP_NONE);
        }
        if !self.children_arena.slice(error_children).is_empty() {
          let node = self.emit_from(SyntaxKind::Error, error_children);
          self.children_arena.push(children, node);
        } else {
          self.children_arena.finish(error_children);
        }
        break;
      }
      if early_exit.is_some() {
        // Unexpected early exit from a child: consume as error
        let error_children = self.children_arena.new_frame();
        loop {
          let next = self.lex_ctx.peek_md(SKIP_NONE);
          if next.token.kind() == SyntaxKind::Eof {
            break;
          }
          self.advance_md(error_children, SKIP_NONE);
        }
        if !self.children_arena.slice(error_children).is_empty() {
          let node = self.emit_from(SyntaxKind::Error, error_children);
          self.children_arena.push(children, node);
        } else {
          self.children_arena.finish(error_children);
        }
        break;
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MarkdownBody);
    self.emit_from(SyntaxKind::MdBody, children)
  }

  /// Parse a block-level element
  /// INVARIANT: Must be at start of line with prefix already consumed
  /// INVARIANT: Block elements do not consume their trailing newline as one newline can end multiple block elements
  pub(in crate::syntax::parse) fn parse_md_block_element(
    &mut self,
    indent: usize,
  ) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.mode() == LexMode::MarkdownBody,
      "[ParseCtx::parse_md_block_element] Lex mode must be MarkdownBody"
    );

    let next = self.lex_ctx.peek_md(SKIP_NONE);
    let (node, early_exit) = match next.token.kind() {
      SyntaxKind::Eof => {
        let children = self.children_arena.new_frame();
        self.advance_md(children, SKIP_NONE);
        (self.emit_from(SyntaxKind::Error, children), None)
      }
      SyntaxKind::Newline => {
        // Blank line separator between blocks
        let children = self.children_arena.new_frame();
        self.advance_md(children, SKIP_NONE);
        (self.emit_from(SyntaxKind::MdBlankLine, children), None)
      }
      _ if self.is_horizontal_rule_start(SKIP_NONE) => {
        let children = self.children_arena.new_frame();
        self.advance_md(children, SKIP_NONE);
        (self.emit_from(SyntaxKind::MdHorizontalRule, children), None)
      }
      _ if self.is_heading_start(SKIP_NONE) => self.parse_heading(),
      _ if self.is_blockquote_start(SKIP_NONE) => self.parse_blockquote(),
      _ if self.is_bullet_list_start(SKIP_NONE) => self.parse_bullet_list(indent),
      _ if self.is_ordered_list_start(SKIP_NONE) => self.parse_ordered_list(indent),
      _ if self.is_table_start(SKIP_NONE) => self.parse_table(),
      _ if self.is_container_start(SKIP_NONE) => self.parse_container_block(indent),
      _ if self.is_container_shorthand_start(SKIP_NONE) => self.parse_container_shorthand(),
      _ if self.is_media_block_start(SKIP_NONE) => self.parse_media(),
      _ if self.is_footnote_definition_start(SKIP_NONE) => self.parse_footnote_definition(),
      _ if self.is_link_reference_definition_start(SKIP_NONE) => {
        self.parse_link_reference_definition()
      }
      _ if self.is_code_or_math_block_start(SKIP_NONE) => {
        let children = self.children_arena.new_frame();
        let kind = next.token.kind();
        self.advance_md(children, SKIP_NONE);
        (self.emit_from(kind, children), None)
      }
      _ => self.parse_paragraph(),
    };

    // Invariant check: block elements must not consume their trailing newline (unless exiting early)
    debug_assert!(
      early_exit.is_some()
        || node.kind() == SyntaxKind::MdBlankLine
        || matches!(
          self.lex_ctx.peek_md(SKIP_NONE).token.kind(),
          SyntaxKind::Newline | SyntaxKind::Eof
        ),
      "[ParseCtx::parse_md_block_element] Block element {:?} consumed its trailing newline at offset {}, next token is {:?}",
      node.kind(),
      self.offset(),
      self.lex_ctx.peek_md(SKIP_NONE).token.kind()
    );

    (node, early_exit)
  }

  /// Parse an inline element
  /// INVARIANT: Must not be at a Newline or EOF
  pub(in crate::syntax::parse) fn parse_md_inline_element(
    &mut self,
  ) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      !matches!(
        self.lex_ctx.peek_md(SKIP_NONE).token.kind(),
        SyntaxKind::Newline | SyntaxKind::Eof
      ),
      "[ParseCtx::parse_md_inline_element] Must not be at Newline or EOF"
    );

    let next = self.lex_ctx.peek_md(SKIP_NONE);
    match next.token.kind() {
      SyntaxKind::LBracket => {
        if self.lex_ctx.peek_md_nth(1, SKIP_NONE).token.kind() == SyntaxKind::LBracket {
          if self.lex_ctx.peek_md_nth(2, SKIP_NONE).token.kind() == SyntaxKind::LBracket {
            self.parse_container_shorthand()
          } else {
            self.parse_wiki_link()
          }
        } else if self.is_footnote_ref_start() {
          self.parse_footnote_ref()
        } else {
          self.parse_link()
        }
      }
      SyntaxKind::MdSymbol => {
        let text = next.token.text();
        match text.as_ref().map(|text| text.as_str()).unwrap_or("") {
          "***" | "___" => self.parse_bold_italic(),
          "**" | "__" => self.parse_bold(),
          "*" | "_" => self.parse_italic(),
          "~~" => self.parse_strikethrough(),
          "==" => {
            // Flanking rule: == only opens highlight if followed by non-space (like Obsidian)
            if self.lex_ctx.peek_md_nth(1, SKIP_NONE).token.kind() != SyntaxKind::Whitespace {
              self.parse_highlight()
            } else {
              let children = self.children_arena.new_frame();
              self.advance_md(children, SKIP_NONE);
              (self.emit_from(SyntaxKind::MdText, children), None)
            }
          }
          "%%" => self.parse_comment(),
          "!" => {
            let second = self.lex_ctx.peek_md_nth(1, SKIP_NONE);
            if second.token.kind() == SyntaxKind::LBracket {
              self.parse_media()
            } else {
              self.parse_text()
            }
          }
          "^" => {
            if self.is_block_id_start(0) {
              self.parse_block_id()
            } else {
              self.parse_text()
            }
          }
          _ => self.parse_text(),
        }
      }
      SyntaxKind::InterpStart => {
        let (fragment, early_exit) = self.parse_interp_fragment(0);
        (fragment, early_exit)
      }
      SyntaxKind::InlineMath | SyntaxKind::InlineCode | SyntaxKind::MdEmoji => {
        let kind = next.token.kind();
        let children = self.children_arena.new_frame();
        self.advance_md(children, SKIP_NONE);
        (self.emit_from(kind, children), None)
      }
      _ => self.parse_text(),
    }
  }

  /// Parse a heading: `# ...`, `## ...`, etc
  /// INVARIANT: The next token should be a hash sequence
  pub(in crate::syntax::parse) fn parse_heading(&mut self) -> (GreenNode, Option<ExprCtx>) {
    fn is_hash(token: &SyntaxToken) -> bool {
      token.kind() == SyntaxKind::MdSymbol && token.chars().all(|char| char == '#')
    }
    debug_assert!(
      is_hash(&self.lex_ctx.peek_md(SKIP_NONE).token),
      "[ParseCtx::parse_heading] Expect the next immediate token to be a hash"
    );
    let children = self.children_arena.new_frame();

    self.consume_md_if(
      children,
      SKIP_NONE,
      is_hash,
      TdDiagnosticKind::MissingMarkdownHeadingHash {}.into_error(self.offset(), self.offset()),
    );

    let next_token = &self.lex_ctx.peek_md(SKIP_NONE).token;
    if next_token.kind() != SyntaxKind::Whitespace {
      self.emit_diagnostic(
        TdDiagnosticKind::MissingRequiredSpace {}.into_error(self.offset(), self.offset()),
      );
    } else {
      self.advance_md(children, SKIP_NONE);
    }

    // Require at least one inline element
    let has_inline = {
      let next = self.lex_ctx.peek_md(SKIP_WS);
      !matches!(next.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof)
    };
    if !has_inline {
      self.emit_diagnostic(
        TdDiagnosticKind::MissingSyntaxNode {
          expected: SyntaxKind::MdText,
        }
        .into_error(self.offset(), self.offset()),
      );
    } else {
      // Parse inline elements until newline or EOF
      loop {
        let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
        if matches!(next_kind, SyntaxKind::Newline | SyntaxKind::Eof) {
          break;
        }
        let (inline, early_exit) = self.parse_md_inline_element();
        self.children_arena.push(children, inline);
        if early_exit.is_some() {
          return (self.emit_from(SyntaxKind::MdHeading, children), early_exit);
        }
      }
    }

    (self.emit_from(SyntaxKind::MdHeading, children), None)
  }

  /// Parse a paragraph: consecutive non-blank text lines
  /// INVARIANT: The current line is not blank (caller must ensure there is content)
  pub(in crate::syntax::parse) fn parse_paragraph(&mut self) -> (GreenNode, Option<ExprCtx>) {
    self.expr_ctx_stack.enter(ExprCtx::MdParagraph);
    let children = self.children_arena.new_frame();

    loop {
      // Nested indented blocks (e.g. `  - item`) are only valid at the start of a line
      let block_indent = self.peek_md_past_whitespace_at(0);
      if block_indent > 0 && self.is_md_block_start_at(block_indent) {
        self.consume_md_indent(children);
        let (item, early_exit) = self.parse_md_block_element(block_indent);
        self.children_arena.push(children, item);
        if early_exit.is_some_and(|ctx| !matches!(ctx, ExprCtx::MdParagraph)) {
          self.expr_ctx_stack.exit(ExprCtx::MdParagraph);
          return (
            self.emit_from(SyntaxKind::MdParagraph, children),
            early_exit,
          );
        }
      } else {
        // Consume all inline elements until end of line
        loop {
          let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
          if matches!(next_kind, SyntaxKind::Newline | SyntaxKind::Eof) {
            break;
          }

          let (inline, early_exit) = self.parse_md_inline_element();
          self.children_arena.push(children, inline);
          if early_exit.is_some() {
            self.expr_ctx_stack.exit(ExprCtx::MdParagraph);
            return (
              self.emit_from(SyntaxKind::MdParagraph, children),
              early_exit,
            );
          }
        }
      }

      // Stop at EOF
      let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
      if next_kind == SyntaxKind::Eof {
        break;
      }

      let Some(after_prefix) = self.peek_md_newline_and_prefix(MD_PREFIX_LAX) else {
        break;
      };
      let after = self.lex_ctx.peek_md_nth(after_prefix, SKIP_NONE);
      if matches!(after.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof) {
        break;
      }
      if self.is_md_block_start_at(after_prefix) {
        break;
      }

      // Paragraph continues onto the next line, consume the newline
      self.advance_md(children, SKIP_NONE);
    }

    self.expr_ctx_stack.exit(ExprCtx::MdParagraph);
    (self.emit_from(SyntaxKind::MdParagraph, children), None)
  }

  /// Parse a blockquote: `> ...`
  /// Also handles `> [!type]` Obsidian-style callouts, which become MdContainerBlock
  /// INVARIANT: Expect the next token to be `>`
  pub(in crate::syntax::parse) fn parse_blockquote(&mut self) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
        && self
          .lex_ctx
          .peek_md(SKIP_NONE)
          .token
          .chars()
          .collect::<String>()
          == ">",
      "[ParseCtx::parse_blockquote] Expected >"
    );

    // Check for Obsidian callout: > [!type] optional title
    if self.is_obsidian_callout_start() {
      return self.parse_obsidian_callout();
    }

    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::MdBlockQuote);

    // Consume `>`
    self.advance_md(children, SKIP_NONE);

    // Consume the optional space after `>`
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    }

    // Parse block elements until the blockquote ends
    loop {
      let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
      if next_kind == SyntaxKind::Eof {
        break;
      }
      if matches!(next_kind, SyntaxKind::Newline) {
        if self.peek_md_newline_and_prefix(MD_PREFIX_LAX).is_none() {
          break;
        }
        self.consume_md_newline_and_prefix(children);
        continue;
      }

      let (block, early_exit) = self.parse_md_block_element(0);
      self.children_arena.push(children, block);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdBlockQuote) {
        self.expr_ctx_stack.exit(ExprCtx::MdBlockQuote);
        return (
          self.emit_from(SyntaxKind::MdBlockquote, children),
          early_exit,
        );
      }
      if early_exit == Some(ExprCtx::MdBlockQuote) {
        break;
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdBlockQuote);
    (self.emit_from(SyntaxKind::MdBlockquote, children), None)
  }

  /// Parse a table: `| ... | ... |`
  /// INVARIANT: Next token must be MdSymbol `|`, optionally preceded by whitespace
  pub(in crate::syntax::parse) fn parse_table(&mut self) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.is_table_start(SKIP_NONE),
      "[ParseCtx::parse_table] Expected |"
    );

    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::MdTable);

    self.consume_md_whitespace(children);

    // Parse header row
    let (row, col_count, early_exit) = self.parse_table_row(false);
    let expected_cols = col_count;
    self.children_arena.push(children, row);
    if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdTable) {
      self.expr_ctx_stack.exit(ExprCtx::MdTable);
      return (self.emit_from(SyntaxKind::MdTable, children), early_exit);
    }

    // Parse required separator row
    let sep_start = self.offset();
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() != SyntaxKind::Newline
      || !self.consume_md_newline_and_prefix(children)
    {
      self.emit_diagnostic(
        TdDiagnosticKind::MissingTableSeparatorRow {}.into_error(sep_start, self.offset()),
      );
      self.expr_ctx_stack.exit(ExprCtx::MdTable);
      return (self.emit_from(SyntaxKind::MdTable, children), None);
    }
    // Verify separator row starts with `|` followed by `-`
    let next = self.lex_ctx.peek_md(SKIP_WS);
    let next2 = self.lex_ctx.peek_md_nth(1, SKIP_WS);
    let is_separator = next.token.kind() == SyntaxKind::MdSymbol
      && next.token.text() == Some(IStr::constant_pipe())
      && next2.token.kind() == SyntaxKind::MdSymbol
      && next2
        .token
        .text_str()
        .is_some_and(|text| text.starts_with('-'));
    if !is_separator {
      self.emit_diagnostic(
        TdDiagnosticKind::MissingTableSeparatorRow {}.into_error(sep_start, self.offset()),
      );
      self.expr_ctx_stack.exit(ExprCtx::MdTable);
      return (self.emit_from(SyntaxKind::MdTable, children), None);
    }
    // Consume indentation before separator row
    self.consume_md_whitespace(children);
    let (sep, early_exit) = self.parse_table_separator_row();
    self.children_arena.push(children, sep);
    if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdTable) {
      self.expr_ctx_stack.exit(ExprCtx::MdTable);
      return (self.emit_from(SyntaxKind::MdTable, children), early_exit);
    }

    // Parse body rows
    loop {
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() != SyntaxKind::Newline {
        break;
      }
      // Peek ahead to check if next line starts a table row before consuming newline
      let Some(after_prefix) = self.peek_md_newline_and_prefix(MD_PREFIX_LAX) else {
        break;
      };
      // Skip whitespace after prefix to find the `|`
      let peek_offset = self.peek_md_past_whitespace_at(after_prefix);
      let next = self.lex_ctx.peek_md_nth(peek_offset, SKIP_NONE);
      if next.token.kind() != SyntaxKind::MdSymbol
        || next.token.text() != Some(IStr::constant_pipe())
      {
        break;
      }
      // Confirmed next row, consume newline and prefix
      self.consume_md_newline_and_prefix(children);
      // Consume indentation before data row
      self.consume_md_whitespace(children);
      let row_start = self.offset();
      let (row, col_count, early_exit) = self.parse_table_row(true);
      if col_count != expected_cols {
        self.emit_diagnostic(
          TdDiagnosticKind::TableColumnCountMismatch {
            expected: expected_cols,
            found: col_count,
          }
          .into_error(row_start, self.offset()),
        );
      }
      self.children_arena.push(children, row);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdTable) {
        self.expr_ctx_stack.exit(ExprCtx::MdTable);
        return (self.emit_from(SyntaxKind::MdTable, children), early_exit);
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdTable);
    (self.emit_from(SyntaxKind::MdTable, children), None)
  }

  /// Parse a table row: `| cell | cell |`
  /// Returns the node, cell count, and early exit context
  /// INVARIANT: Next token must be MdSymbol `|`
  fn parse_table_row(&mut self, is_data_row: bool) -> (GreenNode, usize, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
        && self
          .lex_ctx
          .peek_md(SKIP_NONE)
          .token
          .chars()
          .collect::<String>()
          == "|",
      "[ParseCtx::parse_table_row] Expected |"
    );

    let row_kind = if is_data_row {
      SyntaxKind::MdTableDataRow
    } else {
      SyntaxKind::MdTableHeaderRow
    };

    let children = self.children_arena.new_frame();
    let mut cell_count = 0;

    self.expr_ctx_stack.enter(ExprCtx::MdTableRow);

    // Consume leading `|`
    self.advance_md(children, SKIP_NONE);

    loop {
      // Check for end of row
      let next = self.lex_ctx.peek_md(SKIP_NONE);
      if matches!(next.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof) {
        break;
      }

      // Parse a cell
      let (cell, early_exit) = self.parse_table_cell();
      self.children_arena.push(children, cell);
      cell_count += 1;
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdTableRow) {
        self.expr_ctx_stack.exit(ExprCtx::MdTableRow);
        return (self.emit_from(row_kind, children), cell_count, early_exit);
      }

      // Consume `|` separator
      let next = self.lex_ctx.peek_md(SKIP_NONE);
      if next.token.kind() == SyntaxKind::MdSymbol
        && next.token.text() == Some(IStr::constant_pipe())
      {
        self.advance_md(children, SKIP_NONE);
      } else {
        break;
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdTableRow);
    (self.emit_from(row_kind, children), cell_count, None)
  }

  /// Parse a table separator row: `| --- | --- |`
  /// INVARIANT: Next token must be MdSymbol `|`
  fn parse_table_separator_row(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::MdTableRow);

    // Consume everything until Newline or EOF
    loop {
      let next = self.lex_ctx.peek_md(SKIP_NONE);
      if matches!(next.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof) {
        break;
      }
      self.advance_md(children, SKIP_NONE);
    }

    self.expr_ctx_stack.exit(ExprCtx::MdTableRow);
    (
      self.emit_from(SyntaxKind::MdTableSeparatorRow, children),
      None,
    )
  }

  /// Parse a table cell: inline content until `|` or end of line
  fn parse_table_cell(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::MdTableCell);

    // Skip leading whitespace
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    }

    loop {
      let next = self.lex_ctx.peek_md(SKIP_NONE);
      // End on `|`, Newline, or EOF
      if matches!(next.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof) {
        break;
      }
      if next.token.kind() == SyntaxKind::MdSymbol
        && next.token.text() == Some(IStr::constant_pipe())
      {
        break;
      }

      let (inline, early_exit) = self.parse_md_inline_element();
      self.children_arena.push(children, inline);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdTableCell) {
        self.expr_ctx_stack.exit(ExprCtx::MdTableCell);
        return (
          self.emit_from(SyntaxKind::MdTableCell, children),
          early_exit,
        );
      }
      if early_exit == Some(ExprCtx::MdTableCell) {
        break;
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdTableCell);
    (self.emit_from(SyntaxKind::MdTableCell, children), None)
  }

  /// Parse a bullet list: `- ...` or `* ...` or `+ ...`
  /// INVARIANT: Must be after prefix. Next token must be MdSymbol `-`, `*`, or `+`
  pub(in crate::syntax::parse) fn parse_bullet_list(
    &mut self,
    indent: usize,
  ) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      {
        let peek = self.lex_ctx.peek_md(SKIP_NONE);
        peek.token.kind() == SyntaxKind::MdSymbol && {
          let text: String = peek.token.chars().collect();
          text == "-" || text == "*" || text == "+"
        }
      },
      "[ParseCtx::parse_bullet_list] Expected -, *, or +"
    );

    let children = self.children_arena.new_frame();
    let bullet: String = self.lex_ctx.peek_md(SKIP_NONE).token.chars().collect();

    let list_ctx = ExprCtx::MdUnorderedList { indent };
    self.expr_ctx_stack.enter(list_ctx);

    // Parse first list item
    let (item, early_exit) = self.parse_next_bullet_item(&bullet);
    self.children_arena.push(children, item);
    if early_exit.is_some_and(|ctx| !matches!(ctx, ExprCtx::MdUnorderedList { .. })) {
      self.expr_ctx_stack.exit(list_ctx);
      return (
        self.emit_from(SyntaxKind::MdBulletList, children),
        early_exit,
      );
    }

    // Parse remaining list items
    while let Some(after_prefix) = self.peek_md_multinewline_and_prefix(MD_PREFIX_EXACT) {
      let next = self.lex_ctx.peek_md_nth(after_prefix, SKIP_NONE);
      if next.token.kind() != SyntaxKind::MdSymbol {
        break;
      }
      let text: String = next.token.chars().collect();
      if text != bullet {
        break;
      }
      // Require whitespace or newline after the bullet to distinguish from e.g. `->` arrows
      let after = self
        .lex_ctx
        .peek_md_nth(after_prefix + 1, SKIP_NONE)
        .token
        .kind();
      if !matches!(
        after,
        SyntaxKind::Whitespace | SyntaxKind::Newline | SyntaxKind::Eof
      ) {
        break;
      }
      // Confirmed sibling: consume the newlines and prefix
      self.consume_md_multinewline_and_prefix(children);

      let (item, early_exit) = self.parse_next_bullet_item(&bullet);
      self.children_arena.push(children, item);
      if early_exit.is_some_and(|ctx| !matches!(ctx, ExprCtx::MdUnorderedList { .. })) {
        self.expr_ctx_stack.exit(list_ctx);
        return (
          self.emit_from(SyntaxKind::MdBulletList, children),
          early_exit,
        );
      }
    }

    self.expr_ctx_stack.exit(list_ctx);
    (self.emit_from(SyntaxKind::MdBulletList, children), None)
  }

  fn parse_next_bullet_item(&mut self, bullet: &str) -> (GreenNode, Option<ExprCtx>) {
    // Check if a checkbox follows the bullet and space
    if self.lex_ctx.peek_md_nth(2, SKIP_NONE).token.kind() == SyntaxKind::LBracket {
      let inner: String = self
        .lex_ctx
        .peek_md_nth(3, SKIP_NONE)
        .token
        .chars()
        .collect();
      if (inner == " " || inner.to_lowercase() == "x")
        && self.lex_ctx.peek_md_nth(4, SKIP_NONE).token.kind() == SyntaxKind::RBracket
      {
        return self.parse_task_list_item(bullet);
      }
    }
    self.parse_bullet_list_item(bullet)
  }

  /// Parse a bullet list item: `- content` or `* content` or `+ content`
  /// INVARIANT: Next token must be the bullet marker matching `bullet`
  fn parse_bullet_list_item(&mut self, bullet: &str) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      {
        let peek = self.lex_ctx.peek_md(SKIP_NONE);
        peek.token.kind() == SyntaxKind::MdSymbol && peek.token.text_str() == Some(bullet)
      },
      "[ParseCtx::parse_bullet_list_item] Expected bullet marker"
    );

    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::MdUnorderedListItem);

    // Consume the bullet marker
    self.advance_md(children, SKIP_NONE);

    // Require a space after the bullet
    let after_bullet = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
    if after_bullet == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    } else if !matches!(after_bullet, SyntaxKind::Newline | SyntaxKind::Eof) {
      self.emit_diagnostic(
        TdDiagnosticKind::MissingRequiredSpace {}.into_error(self.offset(), self.offset()),
      );
    }

    // Parse block elements until end of list item
    let mut block_indent: usize = 0;
    loop {
      let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
      if next_kind == SyntaxKind::Eof {
        break;
      }
      // Newline: peek past blank lines and check if the expected prefix still matches (if not it breaks the current item)
      if next_kind == SyntaxKind::Newline {
        if self
          .peek_md_multinewline_and_prefix(MD_PREFIX_EXACT)
          .is_none()
        {
          break;
        }
        self.consume_md_multinewline_and_prefix(children);
        block_indent = self.consume_md_indent(children);
        let next = self.lex_ctx.peek_md(SKIP_NONE);
        if matches!(next.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof) {
          break;
        }
        continue;
      }

      let (block, early_exit) = self.parse_md_block_element(block_indent);
      self.children_arena.push(children, block);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdUnorderedListItem) {
        self.expr_ctx_stack.exit(ExprCtx::MdUnorderedListItem);
        return (
          self.emit_from(SyntaxKind::MdBulletListItem, children),
          early_exit,
        );
      }
      if early_exit == Some(ExprCtx::MdUnorderedListItem) {
        break;
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdUnorderedListItem);
    (self.emit_from(SyntaxKind::MdBulletListItem, children), None)
  }

  fn parse_task_list_item(&mut self, _bullet: &str) -> (GreenNode, Option<ExprCtx>) {
    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::MdTaskListItem);

    // Consume the bullet marker
    self.advance_md(children, SKIP_NONE);

    // Consume the space after the bullet
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    }

    // Consume the checkbox: `[` inner `]`
    let checkbox_children = self.children_arena.new_frame();
    self.advance_md(checkbox_children, SKIP_NONE); // `[`
    self.advance_md(checkbox_children, SKIP_NONE); // ` ` or `x`
    self.advance_md(checkbox_children, SKIP_NONE); // `]`
    let node = self.emit_from(SyntaxKind::MdCheckbox, checkbox_children);
    self.children_arena.push(children, node);

    // Parse block elements until end of task list item
    let mut block_indent: usize = 0;
    loop {
      let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();

      if next_kind == SyntaxKind::Eof {
        break;
      }

      // Newline: continue if prefix matches, break if indent dropped
      // Sibling detection is in the parent list parser
      if next_kind == SyntaxKind::Newline {
        if self
          .peek_md_multinewline_and_prefix(MD_PREFIX_EXACT)
          .is_none()
        {
          break;
        }
        self.consume_md_multinewline_and_prefix(children);
        block_indent = self.consume_md_indent(children);
        let next = self.lex_ctx.peek_md(SKIP_NONE);
        if matches!(next.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof) {
          break;
        }
        continue;
      }

      let (block, early_exit) = self.parse_md_block_element(block_indent);
      self.children_arena.push(children, block);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdTaskListItem) {
        self.expr_ctx_stack.exit(ExprCtx::MdTaskListItem);
        return (
          self.emit_from(SyntaxKind::MdTaskListItem, children),
          early_exit,
        );
      }
      if early_exit == Some(ExprCtx::MdTaskListItem) {
        break;
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdTaskListItem);
    (self.emit_from(SyntaxKind::MdTaskListItem, children), None)
  }

  /// Parse an ordered list: `1. ...`
  /// INVARIANT: The next tokens must be MdNumber and MdSymbol dot
  pub(in crate::syntax::parse) fn parse_ordered_list(
    &mut self,
    indent: usize,
  ) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdNumber,
      "[ParseCtx::parse_ordered_list] Expected MdNumber"
    );
    debug_assert!(
      self.lex_ctx.peek_md_nth(1, SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
        && self
          .lex_ctx
          .peek_md_nth(1, SKIP_NONE)
          .token
          .chars()
          .collect::<String>()
          == ".",
      "[ParseCtx::parse_ordered_list] Expected . after MdNumber"
    );

    let children = self.children_arena.new_frame();

    let list_ctx = ExprCtx::MdOrderedList { indent };
    self.expr_ctx_stack.enter(list_ctx);

    // Parse first list item
    let (item, early_exit) = self.parse_ordered_list_item();
    self.children_arena.push(children, item);
    if early_exit.is_some_and(|ctx| !matches!(ctx, ExprCtx::MdOrderedList { .. })) {
      self.expr_ctx_stack.exit(list_ctx);
      return (
        self.emit_from(SyntaxKind::MdOrderedList, children),
        early_exit,
      );
    }

    // Parse remaining list items
    while let Some(after_prefix) = self.peek_md_multinewline_and_prefix(MD_PREFIX_EXACT) {
      let next = self.lex_ctx.peek_md_nth(after_prefix, SKIP_NONE);
      if next.token.kind() != SyntaxKind::MdNumber {
        break;
      }
      // Verify `.` follows the number
      let dot = self.lex_ctx.peek_md_nth(after_prefix + 1, SKIP_NONE);
      if dot.token.kind() != SyntaxKind::MdSymbol || dot.token.text() != Some(IStr::constant_dot())
      {
        break;
      }
      // Confirmed sibling: consume the newlines and prefix
      self.consume_md_multinewline_and_prefix(children);

      let (item, early_exit) = self.parse_ordered_list_item();
      self.children_arena.push(children, item);
      if early_exit.is_some_and(|ctx| !matches!(ctx, ExprCtx::MdOrderedList { .. })) {
        self.expr_ctx_stack.exit(list_ctx);
        return (
          self.emit_from(SyntaxKind::MdOrderedList, children),
          early_exit,
        );
      }
    }

    self.expr_ctx_stack.exit(list_ctx);
    (self.emit_from(SyntaxKind::MdOrderedList, children), None)
  }

  /// Parse an ordered list item: `1. content`
  /// INVARIANT: Next token must be MdNumber followed by `.`
  fn parse_ordered_list_item(&mut self) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdNumber,
      "[ParseCtx::parse_ordered_list_item] Expected MdNumber"
    );

    let children = self.children_arena.new_frame();

    // Marker width = number width + `.` + space (e.g. `1. ` = 3, `10. ` = 4)
    let number_width = self.lex_ctx.peek_md(SKIP_NONE).token.text_len();
    let marker_width = number_width + 2; // +1 for `.`, +1 for space
    let item_ctx = ExprCtx::MdOrderedListItem { marker_width };
    self.expr_ctx_stack.enter(item_ctx);

    // Consume the number
    self.advance_md(children, SKIP_NONE);

    // Consume `.`
    self.consume_md_if(
      children,
      SKIP_NONE,
      |token| token.kind() == SyntaxKind::MdSymbol && token.text() == Some(IStr::constant_dot()),
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdOrderedListItem,
      }
      .into_error(self.offset(), self.offset()),
    );

    // Require a space after `.`
    let after_dot = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
    if after_dot == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    } else if !matches!(after_dot, SyntaxKind::Newline | SyntaxKind::Eof) {
      self.emit_diagnostic(
        TdDiagnosticKind::MissingRequiredSpace {}.into_error(self.offset(), self.offset()),
      );
    }

    // Parse block elements until end of list item
    let mut block_indent: usize = 0;
    loop {
      let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
      if next_kind == SyntaxKind::Eof {
        break;
      }
      // Newline: continue if prefix matches, break if indent dropped.
      // Sibling detection is in the parent list parser.
      if next_kind == SyntaxKind::Newline {
        if self
          .peek_md_multinewline_and_prefix(MD_PREFIX_EXACT)
          .is_none()
        {
          break;
        }
        self.consume_md_multinewline_and_prefix(children);
        block_indent = self.consume_md_indent(children);
        let next = self.lex_ctx.peek_md(SKIP_NONE);
        if matches!(next.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof) {
          break;
        }
        continue;
      }

      let (block, early_exit) = self.parse_md_block_element(block_indent);
      self.children_arena.push(children, block);
      if early_exit.is_some_and(|ctx| ctx != item_ctx) {
        self.expr_ctx_stack.exit(item_ctx);
        return (
          self.emit_from(SyntaxKind::MdOrderedListItem, children),
          early_exit,
        );
      }
      if early_exit == Some(item_ctx) {
        break;
      }
    }

    self.expr_ctx_stack.exit(item_ctx);
    (
      self.emit_from(SyntaxKind::MdOrderedListItem, children),
      None,
    )
  }

  /// Parse a container block: `::: label ... :::`
  /// INVARIANT: Expect ::: to be the next token, all spaces must already be consumed and passed
  pub(in crate::syntax::parse) fn parse_container_block(
    &mut self,
    indent: usize,
  ) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
        && self
          .lex_ctx
          .peek_md(SKIP_NONE)
          .token
          .chars()
          .collect::<String>()
          == ":::",
      "[ParseCtx::parse_container_block] Expected :::"
    );

    let children = self.children_arena.new_frame();
    let open_offset = self.offset();

    // Consume `:::`
    self.advance_md(children, SKIP_NONE);

    // Create context based on indentation
    let container_ctx = ExprCtx::MdContainerBlock { indent };
    self.expr_ctx_stack.enter(container_ctx);

    // Consume optional space between `:::` and the label
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    }

    // Require a label identifier (supports kebab-case like directory-index)
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() != SyntaxKind::Ident {
      self.emit_diagnostic(
        TdDiagnosticKind::MissingSyntaxNode {
          expected: SyntaxKind::Ident,
        }
        .into_error(self.offset(), self.offset()),
      );
    } else {
      self.consume_kebab_ident(children);
    }

    // Container props (`{key=value key=value}`)
    if self.lex_ctx.peek_md(SKIP_WS).token.kind() == SyntaxKind::LBrace {
      let (props, early_exit) = self.parse_container_prop_block();
      self.children_arena.push(children, props);
      if early_exit.is_some_and(|ctx| ctx != container_ctx) {
        self.expr_ctx_stack.exit(container_ctx);
        return (
          self.emit_from(SyntaxKind::MdContainerBlock, children),
          early_exit,
        );
      }
      if early_exit == Some(container_ctx)
        && let Some(ctx) = self.synchronize_container_block(children)
      {
        self.expr_ctx_stack.exit(container_ctx);
        return (
          self.emit_from(SyntaxKind::MdContainerBlock, children),
          Some(ctx),
        );
      }
    }

    // Consume optional title text after the label until newline
    loop {
      let next = self.lex_ctx.peek_md(SKIP_NONE);

      if next.token.kind() == SyntaxKind::Newline || next.token.kind() == SyntaxKind::Eof {
        break;
      }
      self.advance_md(children, SKIP_NONE);
    }

    // Consume the newline after the label/title
    self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::Newline,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::Newline,
      }
      .into_error(self.offset(), self.offset()),
    );

    // Parse block elements until closing `:::` or EOF
    // The container creates a new indentation context: inner elements start at indent 0
    loop {
      let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
      if next_kind == SyntaxKind::Eof {
        break;
      }

      // Check for closing `:::` at the same indentation level as the opening
      // The closing `:::` should appear right after the full current prefix
      let check_position = if next_kind == SyntaxKind::Newline {
        match self.peek_md_multinewline_and_prefix(MD_PREFIX_EXACT) {
          Some(position) => position,
          None => break,
        }
      } else {
        // Cannot satisfy prefix, break
        let prefix_length = self.expr_ctx_stack.md_prefix_tokens().len();
        if prefix_length > 0 && self.peek_md_prefix_at(0, MD_PREFIX_EXACT).is_none() {
          break;
        }
        prefix_length
      };

      // Found closing ::: (bare, not followed by a label for nested container)
      if self.is_container_close_at(check_position) {
        break;
      }

      // Parse slot
      let (slot, early_exit) = self.parse_container_slot();
      self.children_arena.push(children, slot);

      // Not handler ctx, delegate
      if early_exit.is_some_and(|ctx| ctx != container_ctx) {
        self.expr_ctx_stack.exit(container_ctx);
        return (
          self.emit_from(SyntaxKind::MdContainerBlock, children),
          early_exit,
        );
      } else if early_exit.is_some() {
        let error_children = self.children_arena.new_frame();
        let ctx = self.consume_or_delegate_md(container_ctx, error_children); // Consume at least 1 token
        if !self.children_arena.slice(error_children).is_empty() {
          let node = self.emit_from(SyntaxKind::Error, error_children);
          self.children_arena.push(children, node);
        } else {
          self.children_arena.finish(error_children);
        }
        if ctx.is_some() {
          self.expr_ctx_stack.exit(container_ctx);
          return (
            self.emit_from(SyntaxKind::MdContainerBlock, children),
            early_exit,
          );
        }
      }

      // Eat the newline after slot
      if self.lex_ctx.peek_md(SKIP_WS).token.kind() == SyntaxKind::Newline {
        self.advance_md(children, SKIP_WS);
      }

      let next = self
        .lex_ctx
        .peek_md_nth(self.expr_ctx_stack.md_prefix_tokens().len(), SKIP_NONE);
      // Find slot separator after prefix
      if next.token.kind() == SyntaxKind::MdSymbol
        && next.token.text() == Some(IStr::constant_triple_eq())
      {
        // Consume prefix
        if !self.consume_md_prefix(children) {
          continue;
        }

        let separator_children = self.children_arena.new_frame();
        self.advance_md(separator_children, SKIP_NONE); // Consume ===

        // Consume Ident
        let start_offset = self.offset();
        let end_offset = start_offset + self.lex_ctx.peek_md(SKIP_WS).token.text_len();
        self.consume_md_if(
          separator_children,
          SKIP_WS,
          |token| token.kind() == SyntaxKind::Ident,
          TdDiagnosticKind::MissingSyntaxNode {
            expected: SyntaxKind::Ident,
          }
          .into_error(start_offset, end_offset),
        );

        // Consume redundant tokens till end of line
        let error_children = self.children_arena.new_frame();
        while !matches!(
          self.lex_ctx.peek_md(SKIP_WS).token.kind(),
          SyntaxKind::Newline | SyntaxKind::Eof
        ) {
          let start_offset = self.offset();
          let end_offset = start_offset + self.lex_ctx.peek_md(SKIP_WS).token.text_len();
          self.advance_md(error_children, SKIP_WS);
          self.emit_diagnostic(
            TdDiagnosticKind::UnexpectedContainerSlotSeparatorToken {}
              .into_error(start_offset, end_offset),
          )
        }

        if !self.children_arena.slice(error_children).is_empty() {
          let error_node = self.emit_from(SyntaxKind::Error, error_children);
          self.children_arena.push(separator_children, error_node);
        } else {
          self.children_arena.finish(error_children);
        }

        // Consume the newline of the separator
        if self.lex_ctx.peek_md(SKIP_WS).token.kind() == SyntaxKind::Newline {
          self.advance_md(separator_children, SKIP_WS);
        }

        let separator = self.emit_from(SyntaxKind::MdContainerSlotSeparator, separator_children);
        self.children_arena.push(children, separator);
      }
    }

    // Consume newlines and prefix before the closing `:::`
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Newline {
      self.consume_md_multinewline_and_prefix(children);
    } else if !self.expr_ctx_stack.md_prefix_tokens().is_empty() {
      // The newline was already consumed by the slot loop; consume just the prefix
      self.consume_md_prefix(children);
    }

    // Consume closing `:::`
    self.consume_md_if(
      children,
      SKIP_WS,
      |token| {
        token.kind() == SyntaxKind::MdSymbol && token.text() == Some(IStr::constant_triple_colon())
      },
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdContainerBlock,
      }
      .into_error(open_offset, self.offset()),
    );

    self.expr_ctx_stack.exit(container_ctx);
    (self.emit_from(SyntaxKind::MdContainerBlock, children), None)
  }

  /// Parse [[[identifier {props}]]] as a self-closing container shorthand
  /// INVARIANT: Expect [[[ to be the next three tokens
  pub(in crate::syntax::parse) fn parse_container_shorthand(
    &mut self,
  ) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::LBracket
        && self.lex_ctx.peek_md_nth(1, SKIP_NONE).token.kind() == SyntaxKind::LBracket
        && self.lex_ctx.peek_md_nth(2, SKIP_NONE).token.kind() == SyntaxKind::LBracket,
      "[ParseCtx::parse_container_shorthand] Expected [[["
    );

    let children = self.children_arena.new_frame();

    // Consume [[[
    self.advance_md(children, SKIP_NONE);
    self.advance_md(children, SKIP_NONE);
    self.advance_md(children, SKIP_NONE);

    // Drain whitespace between [[ and the label (e.g. [[ toc ]])
    while self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    }

    // Require a label identifier (supports kebab-case like directory-index)
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() != SyntaxKind::Ident {
      self.emit_diagnostic(
        TdDiagnosticKind::MissingSyntaxNode {
          expected: SyntaxKind::Ident,
        }
        .into_error(self.offset(), self.offset()),
      );
    } else {
      self.consume_kebab_ident(children);
    }

    // Optional props block {key=value key="quoted string value"}
    if self.lex_ctx.peek_md(SKIP_WS).token.kind() == SyntaxKind::LBrace {
      let (props, _) = self.parse_container_prop_block();
      self.children_arena.push(children, props);
    }

    // Consume ]]] - skip whitespace before first ] to allow [[[ label ]]] spacing
    self.consume_md(
      children,
      SKIP_WS,
      SyntaxKind::RBracket,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::RBracket,
      }
      .into_error(self.offset(), self.offset()),
    );
    self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::RBracket,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::RBracket,
      }
      .into_error(self.offset(), self.offset()),
    );
    self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::RBracket,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::RBracket,
      }
      .into_error(self.offset(), self.offset()),
    );

    (
      self.emit_from(SyntaxKind::MdContainerShorthand, children),
      None,
    )
  }

  #[inline]
  /// INVARIANT: Next two tokens are `[[`
  pub(in crate::syntax::parse) fn parse_wiki_link(&mut self) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::LBracket
        && self.lex_ctx.peek_md_nth(1, SKIP_NONE).token.kind() == SyntaxKind::LBracket,
      "[ParseCtx::parse_wiki_link] Expected [["
    );

    let children = self.children_arena.new_frame();

    // Consume `[[`
    self.advance_md(children, SKIP_NONE);
    self.advance_md(children, SKIP_NONE);

    // Parse target: everything up to `|`, `]]`, newline or EOF
    // Target may contain `#` separating note name from fragment
    let target_children = self.children_arena.new_frame();
    loop {
      let next = self.lex_ctx.peek_md(SKIP_NONE);
      match next.token.kind() {
        SyntaxKind::Newline | SyntaxKind::Eof => break,
        SyntaxKind::MdSymbol if next.token.text() == Some(IStr::constant_pipe()) => break,
        SyntaxKind::RBracket => {
          if self.lex_ctx.peek_md_nth(1, SKIP_NONE).token.kind() == SyntaxKind::RBracket {
            break;
          }
          self.advance_md(target_children, SKIP_NONE);
        }
        _ => {
          self.advance_md(target_children, SKIP_NONE);
        }
      }
    }
    let node = self.emit_from(SyntaxKind::MdWikiLinkTarget, target_children);
    self.children_arena.push(children, node);

    // Parse optional display text after `|`
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
      && self
        .lex_ctx
        .peek_md(SKIP_NONE)
        .token
        .chars()
        .collect::<String>()
        == "|"
    {
      // Consume `|`
      self.advance_md(children, SKIP_NONE);

      let display_children = self.children_arena.new_frame();
      loop {
        let next = self.lex_ctx.peek_md(SKIP_NONE);
        match next.token.kind() {
          SyntaxKind::Newline | SyntaxKind::Eof => break,
          SyntaxKind::RBracket => {
            if self.lex_ctx.peek_md_nth(1, SKIP_NONE).token.kind() == SyntaxKind::RBracket {
              break;
            }
            self.advance_md(display_children, SKIP_NONE);
          }
          _ => {
            self.advance_md(display_children, SKIP_NONE);
          }
        }
      }
      let node = self.emit_from(SyntaxKind::MdWikiLinkDisplay, display_children);
      self.children_arena.push(children, node);
    }

    // Consume `]]`
    self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::RBracket,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::RBracket,
      }
      .into_error(self.offset(), self.offset()),
    );
    self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::RBracket,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::RBracket,
      }
      .into_error(self.offset(), self.offset()),
    );

    (self.emit_from(SyntaxKind::MdWikiLink, children), None)
  }

  /// Parse a block ID: `^blockid` (caret followed by `[a-zA-Z0-9-]+`)
  /// INVARIANT: `is_block_id_start(0)` must return true
  pub(in crate::syntax::parse) fn parse_block_id(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let children = self.children_arena.new_frame();
    // Consume `^`
    self.advance_md(children, SKIP_NONE);
    // Consume the identifier part (letters, digits, hyphens)
    self.consume_kebab_ident(children);
    (self.emit_from(SyntaxKind::MdBlockId, children), None)
  }

  /// Check whether a block ID (`^[a-zA-Z0-9-]+`) starts at the given offset.
  /// Also checks that only whitespace/newline/EOF follow the id on the same line.
  fn is_block_id_start(&mut self, skip: usize) -> bool {
    let first = self.lex_ctx.peek_md_nth(skip, SKIP_NONE);
    if !(first.token.kind() == SyntaxKind::MdSymbol
      && first.token.text() == Some(IStr::constant_caret()))
    {
      return false;
    }
    let second = self.lex_ctx.peek_md_nth(skip + 1, SKIP_NONE);
    if second.token.kind() != SyntaxKind::Ident {
      return false;
    }
    // Scan ahead to verify rest of line is only valid block-id chars (kebab) then whitespace/newline/EOF
    let mut position = skip + 2;
    loop {
      let token = self.lex_ctx.peek_md_nth(position, SKIP_NONE);
      match token.token.kind() {
        SyntaxKind::Newline | SyntaxKind::Eof | SyntaxKind::Whitespace => return true,
        SyntaxKind::Ident | SyntaxKind::Number => {}
        SyntaxKind::MdSymbol if token.token.text() == Some(IStr::constant_dash()) => {}
        _ => return false,
      }
      position += 1;
    }
  }

  // Stop on `:::` at matching indent, or EOF
  fn synchronize_container_block(&mut self, children: ScratchVec) -> Option<ExprCtx> {
    let current = self.expr_ctx_stack.current().unwrap();
    let error_children = self.children_arena.new_frame();
    let result = loop {
      let peek = self.lex_ctx.peek_md(SKIP_WS);
      let is_closing = peek.token.kind() == SyntaxKind::MdSymbol
        && peek.token.text() == Some(IStr::constant_triple_colon());
      if is_closing || peek.token.kind() == SyntaxKind::Eof {
        break None;
      }
      if let Some(ctx) = self.consume_or_delegate_md(current, error_children) {
        break Some(ctx);
      }
    };
    if !self.children_arena.slice(error_children).is_empty() {
      let node = self.emit_from(SyntaxKind::Error, error_children);
      self.children_arena.push(children, node);
    } else {
      self.children_arena.finish(error_children);
    }
    result
  }

  /// Parse a container props block: `{key=value}`
  /// INVARIANT: Expect { to be the next NON-WHITESPACE token
  pub(in crate::syntax::parse) fn parse_container_prop_block(
    &mut self,
  ) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_WS).token.kind() == SyntaxKind::LBrace,
      "[ParseCtx::parse_container_prop_block] Expected {{",
    );

    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::MdContainerPropBlock);

    // Consume `{`
    self.advance_md(children, SKIP_WS);

    loop {
      // Consume all trivia
      let next_token = loop {
        let next = self.lex_ctx.peek_md(SKIP_NONE);
        if !matches!(
          next.token.kind(),
          SyntaxKind::Newline | SyntaxKind::Whitespace
        ) {
          break next;
        }
        self.advance_md(children, SKIP_NONE);
      };

      if matches!(
        next_token.token.kind(),
        SyntaxKind::Eof | SyntaxKind::RBrace
      ) {
        break;
      }

      // Look for possible key
      if !matches!(next_token.token.kind(), SyntaxKind::Ident) {
        let error_children = self.children_arena.new_frame();

        let start_offset = self.offset();

        let early_exit = self.consume_or_delegate_md(ExprCtx::MdContainerPropBlock, error_children);

        // No match, emit diagnostic
        self.emit_diagnostic(
          TdDiagnosticKind::UnexpectedContainerPropItem {}.into_error(start_offset, self.offset()),
        );

        let error_node = self.emit_from(SyntaxKind::Error, error_children);

        self.children_arena.push(children, error_node);

        if early_exit.is_some() {
          let start_offset = self.offset();
          let end_offset = self.offset() + self.lex_ctx.peek_md(SKIP_WCN).token.text_len();
          self.emit_diagnostic(
            TdDiagnosticKind::UnclosedContainerPropBlock {}.into_error(start_offset, end_offset),
          );

          self.expr_ctx_stack.exit(ExprCtx::MdContainerPropBlock);
          return (
            self.emit_from(SyntaxKind::MdContainerPropBlock, children),
            early_exit,
          );
        }
        continue;
      }

      let (prop_item, early_exit) = self.parse_container_prop_item();
      self.children_arena.push(children, prop_item);

      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdContainerPropBlock) {
        self.expr_ctx_stack.exit(ExprCtx::MdContainerPropBlock);
        return (
          self.emit_from(SyntaxKind::MdContainerPropBlock, children),
          early_exit,
        );
      } else if early_exit.is_some()
        && let Some(ctx) = self.consume_or_delegate_md(ExprCtx::MdContainerPropBlock, children)
      {
        let start_offset = self.offset();
        let end_offset = self.offset() + self.lex_ctx.peek_md(SKIP_WCN).token.text_len();
        self.emit_diagnostic(
          TdDiagnosticKind::UnclosedContainerPropBlock {}.into_error(start_offset, end_offset),
        );

        self.expr_ctx_stack.exit(ExprCtx::MdContainerPropBlock);
        return (
          self.emit_from(SyntaxKind::MdContainerPropBlock, children),
          Some(ctx),
        );
      }
    }

    let start_offset = self.offset();
    let end_offset = self.offset() + self.lex_ctx.peek_md(SKIP_WCN).token.text_len();
    self.consume_md(
      children,
      SKIP_WCN,
      SyntaxKind::RBrace,
      TdDiagnosticKind::UnclosedContainerPropBlock {}.into_error(start_offset, end_offset),
    );

    self.expr_ctx_stack.exit(ExprCtx::MdContainerPropBlock);

    (
      self.emit_from(SyntaxKind::MdContainerPropBlock, children),
      None,
    )
  }

  /// Parse a container prop item: `key=value`
  /// INVARIANT: Expect ident to be the next NON-WHITESPACE token
  pub(in crate::syntax::parse) fn parse_container_prop_item(
    &mut self,
  ) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_WCN).token.kind() == SyntaxKind::Ident,
      "[ParseCtx::parse_container_prop_item] Expected prop item",
    );

    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::MdContainerPropItem);

    // Consume identifier (supports kebab-case like col-span)
    self.advance_md(children, SKIP_WCN);
    loop {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);
      if peek.token.kind() == SyntaxKind::MdSymbol
        && peek.token.text() == Some(IStr::constant_dash())
        && self.lex_ctx.peek_md_nth(1, SKIP_NONE).token.kind() == SyntaxKind::Ident
      {
        self.advance_md(children, SKIP_NONE); // -
        self.advance_md(children, SKIP_NONE); // ident
      } else {
        break;
      }
    }

    let maybe_eq_token = self.lex_ctx.peek_md(SKIP_NONE);
    if maybe_eq_token.token.kind() != SyntaxKind::MdSymbol
      || maybe_eq_token.token.text().is_none_or(|text| text != "=")
    {
      self.expr_ctx_stack.exit(ExprCtx::MdContainerPropItem);

      return (
        self.emit_from(SyntaxKind::MdContainerPropItem, children),
        None,
      ); // It's ok to not have eq
    }

    self.advance_md(children, SKIP_NONE); // Consume eq

    // Enter prop_value_mode BEFORE peeking so the formula lexer handles full numbers (2.5, 1e3) as single tokens
    self.lex_ctx.enter_prop_value_mode();
    let node = self.parse_js_prop_value();
    self.children_arena.push(children, node);
    self.lex_ctx.exit_prop_value_mode();

    self.expr_ctx_stack.exit(ExprCtx::MdContainerPropItem);

    (
      self.emit_from(SyntaxKind::MdContainerPropItem, children),
      None,
    )
  }

  /// Parse a container slot: `=== <name>\n<content>\n=== <name>`
  /// INVARIANT: Expect content to be next
  /// INVARIANT: It must not consume the ending newline (except if there is an EOF)
  pub(in crate::syntax::parse) fn parse_container_slot(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::MdContainerSlot);

    // Parse block elements until closing `:::`, `===` or EOF
    // The container creates a new indentation context: inner elements start at indent 0
    loop {
      let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
      if next_kind == SyntaxKind::Eof {
        break;
      }

      // Check for closing `:::`, `===` at the same indentation level as the opening
      // The closing `:::`, `===` should appear right after the full current prefix
      let check_position = if next_kind == SyntaxKind::Newline {
        let result = self.peek_md_multinewline_and_prefix(MD_PREFIX_EXACT);
        match result {
          Some(position) => position,
          None => break,
        }
      } else {
        self.expr_ctx_stack.md_prefix_tokens().len()
      };

      // `===` is always a slot separator
      let after_nth = self.lex_ctx.peek_md_nth(check_position, SKIP_NONE);
      if after_nth.token.kind() == SyntaxKind::MdSymbol
        && after_nth.token.text() == Some(IStr::constant_triple_eq())
      {
        break;
      }
      // `:::` closes only if bare (not followed by a label for nested container)
      if self.is_container_close_at(check_position) {
        break;
      }

      // Consume newline and prefix before parsing the next block element
      if next_kind == SyntaxKind::Newline {
        if !self.consume_md_multinewline_and_prefix(children) {
          break;
        }
      } else if !self.expr_ctx_stack.md_prefix_tokens().is_empty()
        && !self.consume_md_prefix(children)
      {
        break;
      }

      let (block, early_exit) = self.parse_md_block_element(0);
      self.children_arena.push(children, block);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdContainerSlot) {
        self.expr_ctx_stack.exit(ExprCtx::MdContainerSlot);
        return (
          self.emit_from(SyntaxKind::MdContainerSlot, children),
          early_exit,
        );
      } else if early_exit.is_some()
        && let Some(ctx) = self.consume_or_delegate_md(ExprCtx::MdContainerSlot, children)
      {
        self.expr_ctx_stack.exit(ExprCtx::MdContainerSlot);
        return (
          self.emit_from(SyntaxKind::MdContainerSlot, children),
          Some(ctx),
        );
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdContainerSlot);
    (self.emit_from(SyntaxKind::MdContainerSlot, children), None)
  }

  /// Parse a link: `[text](url)`
  /// INVARIANT: The next token must be LBracket
  pub(in crate::syntax::parse) fn parse_link(&mut self) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::LBracket,
      "[ParseCtx::parse_link] Expected ["
    );

    let children = self.children_arena.new_frame();
    let open_offset = self.offset();

    // Consume `[`
    let ok = self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::LBracket,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdLink,
      }
      .into_error(open_offset, open_offset),
    );
    if !ok {
      let handler = self
        .expr_ctx_stack
        .find_handler(&self.lex_ctx.peek_md(SKIP_NONE).token);
      return (self.emit_from(SyntaxKind::MdLink, children), handler);
    }

    self.expr_ctx_stack.enter(ExprCtx::MdLinkText);

    // Parse link text as inline elements until `]`, Newline, or EOF
    // Links may not contain other links (CommonMark 6.3)
    let mut alt_children = self.children_arena.new_frame();
    loop {
      let next = self.lex_ctx.peek_md(SKIP_NONE);
      if matches!(
        next.token.kind(),
        SyntaxKind::RBracket | SyntaxKind::Newline | SyntaxKind::Eof
      ) {
        break;
      }

      // Check if the current token starts an inline element (bold, italic, etc.) but exclude LBracket since links cannot nest
      if next.token.kind() != SyntaxKind::LBracket && self.is_md_inline_start() {
        if !self.children_arena.slice(alt_children).is_empty() {
          let node = self.emit_from(SyntaxKind::MdText, alt_children);
          self.children_arena.push(children, node);
        } else {
          self.children_arena.finish(alt_children);
        }
        let (inline, early_exit) = self.parse_md_inline_element();
        self.children_arena.push(children, inline);
        if let Some(ctx) = early_exit {
          self.expr_ctx_stack.exit(ExprCtx::MdLinkText);
          return (self.emit_from(SyntaxKind::MdLink, children), Some(ctx));
        }
        alt_children = self.children_arena.new_frame();
        continue;
      }

      // Plain text token, respects context boundaries (stops at `]`)
      if let Some(ctx) = self.consume_or_delegate_md(ExprCtx::MdLinkText, alt_children) {
        let node = self.emit_from(SyntaxKind::MdText, alt_children);
        self.children_arena.push(children, node);
        self.expr_ctx_stack.exit(ExprCtx::MdLinkText);
        return (self.emit_from(SyntaxKind::MdLink, children), Some(ctx));
      }
    }
    if !self.children_arena.slice(alt_children).is_empty() {
      let node = self.emit_from(SyntaxKind::MdText, alt_children);
      self.children_arena.push(children, node);
    } else {
      self.children_arena.finish(alt_children);
    }
    let is_unclosed = !matches!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind(),
      SyntaxKind::RBracket
    );

    // Hit newline or EOF before ]: treat the whole thing as plain text
    if is_unclosed {
      self.expr_ctx_stack.exit(ExprCtx::MdLinkText);
      return (self.emit_from(SyntaxKind::MdText, children), None);
    }

    // Consume `]`
    let ok = self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::RBracket,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdLink,
      }
      .into_error(open_offset, open_offset),
    );
    self.expr_ctx_stack.exit(ExprCtx::MdLinkText);
    if !ok {
      let handler = self
        .expr_ctx_stack
        .find_handler(&self.lex_ctx.peek_md(SKIP_NONE).token);
      return (self.emit_from(SyntaxKind::MdLink, children), handler);
    }

    // `[text][label]` or `[label][]` -> reference-style link
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::LBracket {
      self.advance_md(children, SKIP_NONE);
      let label_children = self.children_arena.new_frame();
      while !matches!(
        self.lex_ctx.peek_md(SKIP_NONE).token.kind(),
        SyntaxKind::RBracket | SyntaxKind::Newline | SyntaxKind::Eof
      ) {
        self.advance_md(label_children, SKIP_NONE);
      }
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::RBracket {
        let node = self.emit_from(SyntaxKind::MdLinkLabel, label_children);
        self.children_arena.push(children, node);
        self.advance_md(children, SKIP_NONE);
        return (self.emit_from(SyntaxKind::MdReferenceLink, children), None);
      }
      let items = self.children_arena.slice(label_children).to_vec();
      self.children_arena.finish(label_children);
      self.children_arena.extend(children, items);
      return (self.emit_from(SyntaxKind::MdText, children), None);
    }

    // No `(` or `[` after `]` means this is just `[text]`, not a link
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() != SyntaxKind::LParen {
      return (self.emit_from(SyntaxKind::MdText, children), None);
    }

    // Consume `(`
    let ok = self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::LParen,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdLink,
      }
      .into_error(open_offset, open_offset),
    );
    if !ok {
      let handler = self
        .expr_ctx_stack
        .find_handler(&self.lex_ctx.peek_md(SKIP_NONE).token);
      return (self.emit_from(SyntaxKind::MdLink, children), handler);
    }

    self.expr_ctx_stack.enter(ExprCtx::MdLinkUrl);

    // Consume URL tokens until `)`, quote (title start), Newline, or EOF
    let url_children = self.children_arena.new_frame();
    loop {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);
      match peek.token.kind() {
        SyntaxKind::RParen | SyntaxKind::Newline | SyntaxKind::Eof => break,
        SyntaxKind::DqStrStart | SyntaxKind::SqStrStart => break, // title starts
        _ => {
          if let Some(ctx) = self.consume_or_delegate_md(ExprCtx::MdLinkUrl, url_children) {
            let node = self.emit_from(SyntaxKind::MdText, url_children);
            self.children_arena.push(children, node);
            self.expr_ctx_stack.exit(ExprCtx::MdLinkUrl);
            return (self.emit_from(SyntaxKind::MdLink, children), Some(ctx));
          }
        }
      }
    }
    let node = self.emit_from(SyntaxKind::MdText, url_children);
    self.children_arena.push(children, node);

    // If a quoted title follows, parse it as a separate MdText node
    self.parse_link_title(children);

    // Consume `)`
    let ok = self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::RParen,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdLink,
      }
      .into_error(open_offset, open_offset),
    );
    self.expr_ctx_stack.exit(ExprCtx::MdLinkUrl);
    if !ok {
      let handler = self
        .expr_ctx_stack
        .find_handler(&self.lex_ctx.peek_md(SKIP_NONE).token);
      return (self.emit_from(SyntaxKind::MdLink, children), handler);
    }

    (self.emit_from(SyntaxKind::MdLink, children), None)
  }

  /// Parse a media embed: `![alt](src)`
  /// INVARIANT: The next token must be MdSymbol `!` followed by `[`
  pub(in crate::syntax::parse) fn parse_media(&mut self) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
        && self
          .lex_ctx
          .peek_md(SKIP_NONE)
          .token
          .chars()
          .collect::<String>()
          == "!",
      "[ParseCtx::parse_media] Expected !"
    );
    debug_assert!(
      self.lex_ctx.peek_md_nth(1, SKIP_NONE).token.kind() == SyntaxKind::LBracket,
      "[ParseCtx::parse_media] Expected [ after !"
    );

    let children = self.children_arena.new_frame();
    let open_offset = self.offset();

    // Consume `!`
    let ok = self.consume_md_if(
      children,
      SKIP_NONE,
      |token| token.kind() == SyntaxKind::MdSymbol && token.text() == Some(IStr::constant_bang()),
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdMedia,
      }
      .into_error(open_offset, open_offset),
    );
    if !ok {
      let handler = self
        .expr_ctx_stack
        .find_handler(&self.lex_ctx.peek_md(SKIP_NONE).token);
      return (self.emit_from(SyntaxKind::MdMedia, children), handler);
    }

    // Consume `[`
    let ok = self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::LBracket,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdMedia,
      }
      .into_error(open_offset, open_offset),
    );
    if !ok {
      let handler = self
        .expr_ctx_stack
        .find_handler(&self.lex_ctx.peek_md(SKIP_NONE).token);
      return (self.emit_from(SyntaxKind::MdMedia, children), handler);
    }

    self.expr_ctx_stack.enter(ExprCtx::MdLinkText);

    // Collect alt text tokens until `]`, Newline, or EOF
    let alt_children = self.children_arena.new_frame();
    loop {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);
      match peek.token.kind() {
        SyntaxKind::RBracket | SyntaxKind::Newline | SyntaxKind::Eof => break,
        _ => {
          if let Some(ctx) = self.consume_or_delegate_md(ExprCtx::MdLinkText, alt_children) {
            let node = self.emit_from(SyntaxKind::MdText, alt_children);
            self.children_arena.push(children, node);
            self.expr_ctx_stack.exit(ExprCtx::MdLinkText);
            return (self.emit_from(SyntaxKind::MdMedia, children), Some(ctx));
          }
        }
      }
    }
    let is_unclosed = !matches!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind(),
      SyntaxKind::RBracket
    );
    let node = self.emit_from(SyntaxKind::MdText, alt_children);
    self.children_arena.push(children, node);

    // Hit newline or EOF before ]: treat the whole thing as plain text
    if is_unclosed {
      self.expr_ctx_stack.exit(ExprCtx::MdLinkText);
      return (self.emit_from(SyntaxKind::MdText, children), None);
    }

    // Consume `]`
    let ok = self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::RBracket,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdMedia,
      }
      .into_error(open_offset, open_offset),
    );
    self.expr_ctx_stack.exit(ExprCtx::MdLinkText);
    if !ok {
      let handler = self
        .expr_ctx_stack
        .find_handler(&self.lex_ctx.peek_md(SKIP_NONE).token);
      return (self.emit_from(SyntaxKind::MdMedia, children), handler);
    }

    // Consume `(`
    let ok = self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::LParen,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdMedia,
      }
      .into_error(open_offset, open_offset),
    );
    if !ok {
      let handler = self
        .expr_ctx_stack
        .find_handler(&self.lex_ctx.peek_md(SKIP_NONE).token);
      return (self.emit_from(SyntaxKind::MdMedia, children), handler);
    }

    self.expr_ctx_stack.enter(ExprCtx::MdLinkUrl);

    // Consume URL tokens until `)`, quote (title start), Newline, or EOF
    let url_children = self.children_arena.new_frame();
    loop {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);
      match peek.token.kind() {
        SyntaxKind::RParen | SyntaxKind::Newline | SyntaxKind::Eof => break,
        SyntaxKind::DqStrStart | SyntaxKind::SqStrStart => break, // title starts
        _ => {
          if let Some(ctx) = self.consume_or_delegate_md(ExprCtx::MdLinkUrl, url_children) {
            let node = self.emit_from(SyntaxKind::MdText, url_children);
            self.children_arena.push(children, node);
            self.expr_ctx_stack.exit(ExprCtx::MdLinkUrl);
            return (self.emit_from(SyntaxKind::MdMedia, children), Some(ctx));
          }
        }
      }
    }
    let node = self.emit_from(SyntaxKind::MdText, url_children);
    self.children_arena.push(children, node);

    // If a quoted title follows, parse it as a separate MdText node
    self.parse_link_title(children);

    // Consume `)`
    let ok = self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::RParen,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::MdMedia,
      }
      .into_error(open_offset, open_offset),
    );
    self.expr_ctx_stack.exit(ExprCtx::MdLinkUrl);
    if !ok {
      let handler = self
        .expr_ctx_stack
        .find_handler(&self.lex_ctx.peek_md(SKIP_NONE).token);
      return (self.emit_from(SyntaxKind::MdMedia, children), handler);
    }

    (self.emit_from(SyntaxKind::MdMedia, children), None)
  }

  /// Parse an optional quoted title inside a link/media `(url "title")`
  /// Consumes `"title"` or `'title'` and emits the content as an MdText node
  fn parse_link_title(&mut self, children: ScratchVec) {
    let peek = self.lex_ctx.peek_md(SKIP_NONE);
    let (_, end_kind) = match peek.token.kind() {
      SyntaxKind::DqStrStart => (SyntaxKind::DqStrStart, SyntaxKind::DqStrEnd),
      SyntaxKind::SqStrStart => (SyntaxKind::SqStrStart, SyntaxKind::SqStrEnd),
      _ => return,
    };

    // Consume opening quote
    self.advance_md(children, SKIP_NONE);

    // Collect title content tokens until closing quote, `)`, Newline, or EOF
    let title_children = self.children_arena.new_frame();
    loop {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);
      match peek.token.kind() {
        kind if kind == end_kind => break,
        SyntaxKind::RParen | SyntaxKind::Newline | SyntaxKind::Eof => break,
        _ => {
          self.advance_md(title_children, SKIP_NONE);
        }
      }
    }
    let node = self.emit_from(SyntaxKind::MdText, title_children);
    self.children_arena.push(children, node);

    // Consume closing quote if present
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == end_kind {
      self.advance_md(children, SKIP_NONE);
    }
  }

  /// Parse bold text: `**text**`
  /// INVARIANT: The next token must be MdSymbol `**`
  /// Leading whitespace must already be consumed by the caller
  /// Trailing whitespace after the closing delimiter is not consumed
  pub(in crate::syntax::parse) fn parse_bold(&mut self) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
        && self
          .lex_ctx
          .peek_md(SKIP_NONE)
          .token
          .chars()
          .collect::<String>()
          == "**",
      "[ParseCtx::parse_bold] Expected opening **"
    );

    let children = self.children_arena.new_frame();
    let open_offset = self.offset();

    self.expr_ctx_stack.enter(ExprCtx::MdBold);
    self.advance_md(children, SKIP_NONE);

    loop {
      let text: String = self.lex_ctx.peek_md(SKIP_NONE).token.chars().collect();
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol && text == "**" {
        self.advance_md(children, SKIP_NONE);
        break;
      }
      if self.should_end_inline_element(children) {
        self.emit_diagnostic(
          TdDiagnosticKind::UnclosedBold {}.into_error(open_offset, self.offset()),
        );
        break;
      }
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Newline {
        self.advance_md(children, SKIP_NONE);
        continue;
      }
      let (inline, early_exit) = self.parse_md_inline_element();
      self.children_arena.push(children, inline);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdBold) {
        self.expr_ctx_stack.exit(ExprCtx::MdBold);
        return (self.emit_from(SyntaxKind::MdBold, children), early_exit);
      }
      if early_exit == Some(ExprCtx::MdBold)
        && let Some(ctx) = self.synchronize_bold(children)
      {
        self.expr_ctx_stack.exit(ExprCtx::MdBold);
        return (self.emit_from(SyntaxKind::MdBold, children), Some(ctx));
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdBold);
    (self.emit_from(SyntaxKind::MdBold, children), None)
  }

  // Stop on `**`, EOF, or end of inline element
  fn synchronize_bold(&mut self, children: ScratchVec) -> Option<ExprCtx> {
    let error_children = self.children_arena.new_frame();
    let result = loop {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);
      let is_closing = peek.token.kind() == SyntaxKind::MdSymbol
        && peek.token.text() == Some(IStr::constant_double_star());
      if is_closing
        || peek.token.kind() == SyntaxKind::Eof
        || self.should_end_inline_element(children)
      {
        break None;
      }
      if let Some(ctx) = self.consume_or_delegate_md(ExprCtx::MdBold, error_children) {
        break Some(ctx);
      }
    };
    if !self.children_arena.slice(error_children).is_empty() {
      let node = self.emit_from(SyntaxKind::Error, error_children);
      self.children_arena.push(children, node);
    } else {
      self.children_arena.finish(error_children);
    }
    result
  }

  /// Parse italic text: `*text*` or `_text_`
  /// INVARIANT: The next token must be MdSymbol `*` or `_`
  /// Leading whitespace must already be consumed by the caller
  /// Trailing whitespace after the closing delimiter is not consumed
  pub(in crate::syntax::parse) fn parse_italic(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let opening: String = self.lex_ctx.peek_md(SKIP_NONE).token.chars().collect();
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
        && (opening == "*" || opening == "_"),
      "[ParseCtx::parse_italic] Expected opening * or _"
    );

    let ctx = if opening == "*" {
      ExprCtx::MdItalicStar
    } else {
      ExprCtx::MdItalicUnderscore
    };
    let children = self.children_arena.new_frame();
    let open_offset = self.offset();

    self.expr_ctx_stack.enter(ctx);
    self.advance_md(children, SKIP_NONE);

    loop {
      let text: String = self.lex_ctx.peek_md(SKIP_NONE).token.chars().collect();
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
        && (text == "*" || text == "_")
      {
        self.advance_md(children, SKIP_NONE);
        if text != opening {
          self.emit_diagnostic(
            TdDiagnosticKind::MismatchedItalicDelimiter {}.into_error(open_offset, self.offset()),
          );
        }
        break;
      }
      if self.should_end_inline_element(children) {
        self.emit_diagnostic(
          TdDiagnosticKind::UnclosedItalic {}.into_error(open_offset, self.offset()),
        );
        break;
      }
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Newline {
        self.advance_md(children, SKIP_NONE);
        continue;
      }
      let (inline, early_exit) = self.parse_md_inline_element();
      self.children_arena.push(children, inline);
      if early_exit.is_some_and(|handler_ctx| handler_ctx != ctx) {
        self.expr_ctx_stack.exit(ctx);
        return (self.emit_from(SyntaxKind::MdItalic, children), early_exit);
      }
      if early_exit == Some(ctx)
        && let Some(propagate) = self.synchronize_italic(&opening, children)
      {
        self.expr_ctx_stack.exit(ctx);
        return (
          self.emit_from(SyntaxKind::MdItalic, children),
          Some(propagate),
        );
      }
    }

    self.expr_ctx_stack.exit(ctx);
    (self.emit_from(SyntaxKind::MdItalic, children), None)
  }

  // Stop on `*`/`_` matching `opening`, EOF, or end of inline element
  fn synchronize_italic(&mut self, opening: &str, children: ScratchVec) -> Option<ExprCtx> {
    let ctx = if opening == "*" {
      ExprCtx::MdItalicStar
    } else {
      ExprCtx::MdItalicUnderscore
    };
    let error_children = self.children_arena.new_frame();
    let result = loop {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);
      let text: String = peek.token.chars().collect();
      let is_closing = peek.token.kind() == SyntaxKind::MdSymbol && (text == "*" || text == "_");
      if is_closing
        || peek.token.kind() == SyntaxKind::Eof
        || self.should_end_inline_element(children)
      {
        break None;
      }
      if let Some(propagate) = self.consume_or_delegate_md(ctx, error_children) {
        break Some(propagate);
      }
    };
    if !self.children_arena.slice(error_children).is_empty() {
      let node = self.emit_from(SyntaxKind::Error, error_children);
      self.children_arena.push(children, node);
    } else {
      self.children_arena.finish(error_children);
    }
    result
  }

  /// Parse bolditalic text: `***text***`
  /// INVARIANT: The next token must be MdSymbol `***`
  /// Leading whitespace must already be consumed by the caller
  /// Trailing whitespace after the closing delimiter is not consumed
  pub(in crate::syntax::parse) fn parse_bold_italic(&mut self) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
        && self
          .lex_ctx
          .peek_md(SKIP_NONE)
          .token
          .chars()
          .collect::<String>()
          == "***",
      "[ParseCtx::parse_bold_italic] Expected opening ***"
    );

    let children = self.children_arena.new_frame();
    let open_offset = self.offset();

    self.expr_ctx_stack.enter(ExprCtx::MdBoldItalic);
    self.advance_md(children, SKIP_NONE);

    loop {
      let text: String = self.lex_ctx.peek_md(SKIP_NONE).token.chars().collect();
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol && text == "***" {
        self.advance_md(children, SKIP_NONE);
        break;
      }
      if self.should_end_inline_element(children) {
        self.emit_diagnostic(
          TdDiagnosticKind::UnclosedBoldItalic {}.into_error(open_offset, self.offset()),
        );
        break;
      }
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Newline {
        self.advance_md(children, SKIP_NONE);
        continue;
      }
      let (inline, early_exit) = self.parse_md_inline_element();
      self.children_arena.push(children, inline);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdBoldItalic) {
        self.expr_ctx_stack.exit(ExprCtx::MdBoldItalic);
        return (
          self.emit_from(SyntaxKind::MdBoldItalic, children),
          early_exit,
        );
      }
      if early_exit == Some(ExprCtx::MdBoldItalic)
        && let Some(ctx) = self.synchronize_bold_italic(children)
      {
        self.expr_ctx_stack.exit(ExprCtx::MdBoldItalic);
        return (
          self.emit_from(SyntaxKind::MdBoldItalic, children),
          Some(ctx),
        );
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdBoldItalic);
    (self.emit_from(SyntaxKind::MdBoldItalic, children), None)
  }

  // Stop on `***`, EOF, or end of inline element
  fn synchronize_bold_italic(&mut self, children: ScratchVec) -> Option<ExprCtx> {
    let error_children = self.children_arena.new_frame();
    let result = loop {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);
      let is_closing = peek.token.kind() == SyntaxKind::MdSymbol
        && peek.token.text() == Some(IStr::constant_triple_star());
      if is_closing
        || peek.token.kind() == SyntaxKind::Eof
        || self.should_end_inline_element(children)
      {
        break None;
      }
      if let Some(ctx) = self.consume_or_delegate_md(ExprCtx::MdBoldItalic, error_children) {
        break Some(ctx);
      }
    };
    if !self.children_arena.slice(error_children).is_empty() {
      let node = self.emit_from(SyntaxKind::Error, error_children);
      self.children_arena.push(children, node);
    } else {
      self.children_arena.finish(error_children);
    }
    result
  }

  /// Parse strikethrough text: `~~text~~`
  /// INVARIANT: The next token must be MdSymbol `~~`
  /// Leading whitespace must already be consumed by the caller
  /// Trailing whitespace after the closing delimiter is not consumed
  pub(in crate::syntax::parse) fn parse_strikethrough(&mut self) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol
        && self
          .lex_ctx
          .peek_md(SKIP_NONE)
          .token
          .chars()
          .collect::<String>()
          == "~~",
      "[ParseCtx::parse_strikethrough] Expected opening ~~"
    );

    let children = self.children_arena.new_frame();
    let open_offset = self.offset();

    self.expr_ctx_stack.enter(ExprCtx::MdStrikethrough);
    self.advance_md(children, SKIP_NONE);

    loop {
      let text: String = self.lex_ctx.peek_md(SKIP_NONE).token.chars().collect();
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol && text == "~~" {
        self.advance_md(children, SKIP_NONE);
        break;
      }
      if self.should_end_inline_element(children) {
        self.emit_diagnostic(
          TdDiagnosticKind::UnclosedStrikethrough {}.into_error(open_offset, self.offset()),
        );
        break;
      }
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Newline {
        self.advance_md(children, SKIP_NONE);
        continue;
      }
      let (inline, early_exit) = self.parse_md_inline_element();
      self.children_arena.push(children, inline);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdStrikethrough) {
        self.expr_ctx_stack.exit(ExprCtx::MdStrikethrough);
        return (
          self.emit_from(SyntaxKind::MdStrikethrough, children),
          early_exit,
        );
      }
      if early_exit == Some(ExprCtx::MdStrikethrough)
        && let Some(ctx) = self.synchronize_strikethrough(children)
      {
        self.expr_ctx_stack.exit(ExprCtx::MdStrikethrough);
        return (
          self.emit_from(SyntaxKind::MdStrikethrough, children),
          Some(ctx),
        );
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdStrikethrough);
    (self.emit_from(SyntaxKind::MdStrikethrough, children), None)
  }

  // Stop on `~~`, EOF, or end of inline element
  fn synchronize_strikethrough(&mut self, children: ScratchVec) -> Option<ExprCtx> {
    let error_children = self.children_arena.new_frame();
    let result = loop {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);
      let is_closing = peek.token.kind() == SyntaxKind::MdSymbol
        && peek.token.text() == Some(IStr::constant_double_tilde());
      if is_closing
        || peek.token.kind() == SyntaxKind::Eof
        || self.should_end_inline_element(children)
      {
        break None;
      }
      if let Some(ctx) = self.consume_or_delegate_md(ExprCtx::MdStrikethrough, error_children) {
        break Some(ctx);
      }
    };
    if !self.children_arena.slice(error_children).is_empty() {
      let node = self.emit_from(SyntaxKind::Error, error_children);
      self.children_arena.push(children, node);
    } else {
      self.children_arena.finish(error_children);
    }
    result
  }

  fn is_footnote_ref_start(&mut self) -> bool {
    // [^label] where label is one or more Ident/MdNumber/MdSymbol("-") tokens
    let second = self.lex_ctx.peek_md_nth(1, SKIP_NONE);
    if second.token.kind() != SyntaxKind::MdSymbol
      || second.token.text() != Some(IStr::constant_caret())
    {
      return false;
    }
    // Label must start with Ident or MdNumber
    if !matches!(
      self.lex_ctx.peek_md_nth(2, SKIP_NONE).token.kind(),
      SyntaxKind::Ident | SyntaxKind::MdNumber
    ) {
      return false;
    }
    // Scan past the rest of the label to find ]
    self.scan_past_footnote_label(2).is_some()
  }

  // Starting from token at `start_index`, scan past Ident/MdNumber/hyphen tokens
  // Returns the index of the closing ] if found
  fn scan_past_footnote_label(&mut self, start_index: usize) -> Option<usize> {
    let mut index = start_index;
    loop {
      let token = &self.lex_ctx.peek_md_nth(index, SKIP_NONE).token;
      match token.kind() {
        SyntaxKind::Ident | SyntaxKind::MdNumber => index += 1,
        SyntaxKind::MdSymbol if token.text() == Some(IStr::constant_dash()) => index += 1,
        SyntaxKind::RBracket => return Some(index),
        _ => return None,
      }
    }
  }

  pub(in crate::syntax::parse) fn parse_footnote_ref(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let children = self.children_arena.new_frame();
    // Consume [
    self.advance_md(children, SKIP_NONE);
    // Consume ^
    self.advance_md(children, SKIP_NONE);
    // Consume label tokens (Ident, MdNumber, hyphens) until ]
    while !matches!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind(),
      SyntaxKind::RBracket | SyntaxKind::Newline | SyntaxKind::Eof
    ) {
      self.advance_md(children, SKIP_NONE);
    }
    // Consume ]
    self.consume_md(
      children,
      SKIP_NONE,
      SyntaxKind::RBracket,
      TdDiagnosticKind::MissingSyntaxNode {
        expected: SyntaxKind::RBracket,
      }
      .into_error(self.offset(), self.offset()),
    );
    (self.emit_from(SyntaxKind::MdFootnoteRef, children), None)
  }

  pub(in crate::syntax::parse) fn parse_highlight(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let children = self.children_arena.new_frame();
    let open_offset = self.offset();

    // Enter highlight context and consume opening `==`
    self.expr_ctx_stack.enter(ExprCtx::MdHighlight);
    self.advance_md(children, SKIP_NONE);

    loop {
      // Closing `==`
      let text: String = self.lex_ctx.peek_md(SKIP_NONE).token.chars().collect();
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol && text == "==" {
        self.advance_md(children, SKIP_NONE);
        break;
      }
      // Stop at block/EOF boundary if unclosed
      if self.should_end_inline_element(children) {
        self.emit_diagnostic(
          TdDiagnosticKind::UnclosedHighlight {}.into_error(open_offset, self.offset()),
        );
        break;
      }
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Newline {
        self.advance_md(children, SKIP_NONE);
        continue;
      }
      // Parse nested inline content
      let (inline, early_exit) = self.parse_md_inline_element();
      self.children_arena.push(children, inline);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdHighlight) {
        self.expr_ctx_stack.exit(ExprCtx::MdHighlight);
        return (
          self.emit_from(SyntaxKind::MdHighlight, children),
          early_exit,
        );
      }
    }

    self.expr_ctx_stack.exit(ExprCtx::MdHighlight);
    (self.emit_from(SyntaxKind::MdHighlight, children), None)
  }

  pub(in crate::syntax::parse) fn parse_comment(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let children = self.children_arena.new_frame();
    let open_offset = self.offset();

    // Enter comment context and consume opening `%%`
    self.expr_ctx_stack.enter(ExprCtx::MdComment);
    self.advance_md(children, SKIP_NONE);

    loop {
      // Closing `%%`
      let text: String = self.lex_ctx.peek_md(SKIP_NONE).token.chars().collect();
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol && text == "%%" {
        self.advance_md(children, SKIP_NONE);
        break;
      }
      // Stop at block/EOF boundary if unclosed
      if self.should_end_inline_element(children) {
        self.emit_diagnostic(
          TdDiagnosticKind::UnclosedComment {}.into_error(open_offset, self.offset()),
        );
        break;
      }
      if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Newline {
        self.advance_md(children, SKIP_NONE);
        continue;
      }
      // Comments consume tokens as raw text, no inline parsing
      self.advance_md(children, SKIP_NONE);
    }

    self.expr_ctx_stack.exit(ExprCtx::MdComment);
    (self.emit_from(SyntaxKind::MdComment, children), None)
  }

  // Parse a link reference definition (`[label]: url "title"`)
  fn parse_link_reference_definition(&mut self) -> (GreenNode, Option<ExprCtx>) {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::LBracket,
      "[ParseCtx::parse_link_reference_definition] Expected ["
    );
    let children = self.children_arena.new_frame();

    // `[label]:`
    self.advance_md(children, SKIP_NONE);
    let label_children = self.collect_md_tokens_while(|kind| {
      !matches!(
        kind,
        SyntaxKind::RBracket | SyntaxKind::Newline | SyntaxKind::Eof
      )
    });
    let node = self.emit(SyntaxKind::MdLinkLabel, &label_children);
    self.children_arena.push(children, node);
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::RBracket {
      self.advance_md(children, SKIP_NONE);
    }
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::MdSymbol {
      self.advance_md(children, SKIP_NONE);
    }

    // URL
    let ws = self.collect_md_tokens_while(|kind| kind == SyntaxKind::Whitespace);
    self.children_arena.extend(children, ws);
    let url_children = self.collect_md_tokens_while(|kind| {
      !matches!(
        kind,
        SyntaxKind::Whitespace | SyntaxKind::Newline | SyntaxKind::Eof
      )
    });
    if !url_children.is_empty() {
      let node = self.emit(SyntaxKind::MdText, &url_children);
      self.children_arena.push(children, node);
    }

    // Optional title
    let title_ws = self.collect_md_tokens_while(|kind| kind == SyntaxKind::Whitespace);
    let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
    if !title_ws.is_empty() && !matches!(next_kind, SyntaxKind::Newline | SyntaxKind::Eof) {
      self.children_arena.extend(children, title_ws);
      let title_children =
        self.collect_md_tokens_while(|kind| !matches!(kind, SyntaxKind::Newline | SyntaxKind::Eof));
      if !title_children.is_empty() {
        let node = self.emit(SyntaxKind::MdText, &title_children);
        self.children_arena.push(children, node);
      }
    }

    (
      self.emit_from(SyntaxKind::MdLinkReferenceDefinition, children),
      None,
    )
  }

  /// Parse a text run: consecutive plain text, including surrounding whitespace
  /// Consumes leading and trailing spaces
  pub(in crate::syntax::parse) fn parse_text(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let in_table_cell = self.expr_ctx_stack.current() == Some(ExprCtx::MdTableCell);
    let children = self.children_arena.new_frame();

    loop {
      let next = self.lex_ctx.peek_md(SKIP_NONE);
      let next_kind = next.token.kind();
      if matches!(next_kind, SyntaxKind::Newline | SyntaxKind::Eof) {
        break;
      }
      // Inside a table cell, pipe is a cell separator, not text
      // FIXME: Handling `|` here is a bit adhoc, assuming that all block elements eventually delegate to parse_text which can stop at `|`
      if in_table_cell
        && next_kind == SyntaxKind::MdSymbol
        && next.token.text() == Some(IStr::constant_pipe())
      {
        break;
      }
      if self.is_md_inline_start() {
        break;
      }
      self.advance_md(children, SKIP_NONE);
    }

    (self.emit_from(SyntaxKind::MdText, children), None)
  }

  // Obsidian callout: > [!type] optional title, followed by > prefixed body lines
  fn parse_obsidian_callout(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let children = self.children_arena.new_frame();

    self.expr_ctx_stack.enter(ExprCtx::MdBlockQuote);

    // Consume `>`
    self.advance_md(children, SKIP_NONE);

    // Consume optional space after `>`
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    }

    // Consume [!type] - the [ ! ident ] tokens
    self.advance_md(children, SKIP_NONE); // [
    self.advance_md(children, SKIP_NONE); // !
    // Consume kebab-case callout type (e.g. "note", "warning")
    self.consume_kebab_ident(children);
    self.advance_md(children, SKIP_NONE); // ]

    // Consume optional whitespace + title text on the same line
    if self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    }
    // Consume any remaining title text until newline
    while !matches!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind(),
      SyntaxKind::Newline | SyntaxKind::Eof
    ) {
      self.advance_md(children, SKIP_NONE);
    }

    // Parse remaining blockquote body as container content
    let slot_children = self.children_arena.new_frame();
    loop {
      let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
      if next_kind == SyntaxKind::Eof {
        break;
      }
      if matches!(next_kind, SyntaxKind::Newline) {
        if self.peek_md_newline_and_prefix(MD_PREFIX_LAX).is_none() {
          break;
        }
        self.consume_md_newline_and_prefix(slot_children);
        continue;
      }

      let (block, early_exit) = self.parse_md_block_element(0);
      self.children_arena.push(slot_children, block);
      if early_exit.is_some_and(|ctx| ctx != ExprCtx::MdBlockQuote) {
        // Wrap slot children into a MdContainerSlot
        if !self.children_arena.slice(slot_children).is_empty() {
          let node = self.emit_from(SyntaxKind::MdContainerSlot, slot_children);
          self.children_arena.push(children, node);
        } else {
          self.children_arena.finish(slot_children);
        }
        self.expr_ctx_stack.exit(ExprCtx::MdBlockQuote);
        return (
          self.emit_from(SyntaxKind::MdContainerBlock, children),
          early_exit,
        );
      }
      if early_exit == Some(ExprCtx::MdBlockQuote) {
        break;
      }
    }

    if !self.children_arena.slice(slot_children).is_empty() {
      let node = self.emit_from(SyntaxKind::MdContainerSlot, slot_children);
      self.children_arena.push(children, node);
    } else {
      self.children_arena.finish(slot_children);
    }

    self.expr_ctx_stack.exit(ExprCtx::MdBlockQuote);
    (self.emit_from(SyntaxKind::MdContainerBlock, children), None)
  }

  fn parse_footnote_definition(&mut self) -> (GreenNode, Option<ExprCtx>) {
    let children = self.children_arena.new_frame();
    // Consume [
    self.advance_md(children, SKIP_NONE);
    // Consume ^
    self.advance_md(children, SKIP_NONE);
    // Consume label tokens until ]
    while !matches!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind(),
      SyntaxKind::RBracket | SyntaxKind::Newline | SyntaxKind::Eof
    ) {
      self.advance_md(children, SKIP_NONE);
    }
    // Consume ]
    self.advance_md(children, SKIP_NONE);
    // Consume :
    self.advance_md(children, SKIP_NONE);

    // Skip whitespace after :
    while self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    }

    // Consume the rest of the line as inline content
    loop {
      let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
      if matches!(next_kind, SyntaxKind::Newline | SyntaxKind::Eof) {
        break;
      }
      let (inline, _) = self.parse_md_inline_element();
      self.children_arena.push(children, inline);
    }

    (
      self.emit_from(SyntaxKind::MdFootnoteDefinition, children),
      None,
    )
  }

  // Consume a kebab-case identifier (e.g. directory-index)
  // Advances through Ident, MdSymbol("-"), Ident sequences
  fn consume_kebab_ident(&mut self, children: ScratchVec) {
    self.advance_md(children, SKIP_NONE);
    loop {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);
      if peek.token.kind() == SyntaxKind::MdSymbol
        && peek.token.text() == Some(IStr::constant_dash())
        && self.lex_ctx.peek_md_nth(1, SKIP_NONE).token.kind() == SyntaxKind::Ident
      {
        self.advance_md(children, SKIP_NONE); // -
        self.advance_md(children, SKIP_NONE); // ident
      } else {
        break;
      }
    }
  }

  // Consume the expected prefix on the next line
  fn consume_md_prefix(&mut self, children: ScratchVec) -> bool {
    debug_assert!(
      self.lex_ctx.peek_md(SKIP_NONE).token.kind() != SyntaxKind::Newline,
      "[ParseCtx::consume_md_prefix] Should be at line start, not sitting on a Newline"
    );

    let expected_prefix_tokens = self.expr_ctx_stack.md_prefix_tokens().to_vec();
    if expected_prefix_tokens.is_empty() {
      return true;
    }

    let prefix_children = self.children_arena.new_frame(); // Collect children for MdPrefix node

    for expected_prefix_token in &expected_prefix_tokens {
      let peek = self.lex_ctx.peek_md(SKIP_NONE);

      // Mismatch, only tolerate optional whitespace prefix tokens on blank lines
      if peek.token != *expected_prefix_token {
        // Check if can be skipped
        if expected_prefix_token.kind() == SyntaxKind::Whitespace
          && matches!(peek.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof)
        {
          continue;
        }

        // Error!
        self.emit_diagnostic(
          TdDiagnosticKind::MissingExpectedMdPrefix {
            expected_prefix: format!("{:?}", expected_prefix_tokens),
          }
          .into_error(self.offset(), self.offset()),
        );

        // Consume the prefix into a prefix node
        if !self.children_arena.slice(prefix_children).is_empty() {
          let node = self.emit_from(SyntaxKind::MdPrefix, prefix_children);
          self.children_arena.push(children, node);
        } else {
          self.children_arena.finish(prefix_children);
        }
        return false;
      }

      self.advance_md(prefix_children, SKIP_NONE);
    }

    // Consume the prefix into a prefix node
    if !self.children_arena.slice(prefix_children).is_empty() {
      let node = self.emit_from(SyntaxKind::MdPrefix, prefix_children);
      self.children_arena.push(children, node);
    } else {
      self.children_arena.finish(prefix_children);
    }
    true
  }

  fn consume_md_whitespace(&mut self, children: ScratchVec) {
    while self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
    }
  }

  // Consume a newline and the expected prefix on the next line
  fn consume_md_newline_and_prefix(&mut self, children: ScratchVec) -> bool {
    self.advance_md(children, SKIP_WS);
    self.consume_md_prefix(children)
  }

  // Consume one or more newlines (blank lines) and the expected prefix
  fn consume_md_multinewline_and_prefix(&mut self, children: ScratchVec) -> bool {
    self.advance_md(children, SKIP_NONE);
    loop {
      let kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
      if kind == SyntaxKind::Newline {
        self.advance_md(children, SKIP_NONE);
        continue;
      }
      // Skip prefix tokens on blank lines (e.g. bare `>` in blockquotes)
      if matches!(kind, SyntaxKind::Whitespace | SyntaxKind::MdSymbol)
        && let Some(past_prefix) = self.peek_md_prefix_at(0, MD_PREFIX_LAX)
      {
        // The token after the prefix
        let after_nth_token = self
          .lex_ctx
          .peek_md_nth(past_prefix, SKIP_NONE)
          .token
          .kind();

        // If it's a newline, it's a blank line
        if after_nth_token == SyntaxKind::Newline {
          let prefix_children = self.children_arena.new_frame();
          for _ in 0..past_prefix {
            self.advance_md(prefix_children, SKIP_NONE);
          }
          let node = self.emit_from(SyntaxKind::MdPrefix, prefix_children);
          self.children_arena.push(children, node);
          self.advance_md(children, SKIP_NONE);
          continue;
        }
      }
      break;
    }
    self.consume_md_prefix(children)
  }

  // If the next token should be handled by an outer context, return that context
  // Otherwise consume the token into `error_children` for the caller to wrap as Error
  fn consume_or_delegate_md(
    &mut self,
    current: ExprCtx,
    error_children: ScratchVec,
  ) -> Option<ExprCtx> {
    let handler = self
      .expr_ctx_stack
      .find_handler(&self.lex_ctx.peek_md(SKIP_NONE).token);
    if handler.is_some_and(|ctx| ctx != current) {
      return handler;
    }
    self.advance_md(error_children, SKIP_NONE);
    None
  }

  /// Whether the current inline element should end due to EOF or a line boundary
  /// Consumes the newline and prefix if present
  fn should_end_inline_element(&mut self, children: ScratchVec) -> bool {
    let next_kind = self.lex_ctx.peek_md(SKIP_NONE).token.kind();
    if next_kind == SyntaxKind::Eof {
      return true;
    }
    if next_kind == SyntaxKind::Newline {
      self.consume_md_newline_and_prefix(children);
      let after = self.lex_ctx.peek_md(SKIP_NONE);
      if matches!(after.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof) {
        return true;
      }
      if after.token.kind() == SyntaxKind::MdSymbol {
        let text: String = after.token.chars().collect();
        let first = text.chars().next().unwrap_or('\0');
        if matches!(first, '#' | '-' | '*' | '+' | '>' | '|' | ':') {
          return true;
        }
        if text == "===" {
          return self
            .expr_ctx_stack
            .is_inside(|handler_ctx| matches!(handler_ctx, ExprCtx::MdContainerBlock { .. }));
        }
      }
      // Indented table row
      if after.token.kind() == SyntaxKind::Whitespace {
        let after_ws = self.lex_ctx.peek_md(SKIP_WS);
        if after_ws.token.kind() == SyntaxKind::MdSymbol
          && after_ws.token.text() == Some(IStr::constant_pipe())
        {
          return true;
        }
      }
      if after.token.kind() == SyntaxKind::MdNumber {
        return true;
      }
      if matches!(
        after.token.kind(),
        SyntaxKind::CodeBlock | SyntaxKind::MathBlock
      ) {
        return true;
      }
    }
    false
  }

  /// Whether the next token starts an inline element
  fn is_md_inline_start(&mut self) -> bool {
    let next = self.lex_ctx.peek_md(SKIP_NONE);
    match next.token.kind() {
      SyntaxKind::LBracket => true,
      SyntaxKind::InterpStart => true,
      SyntaxKind::InlineMath | SyntaxKind::InlineCode | SyntaxKind::MdEmoji => true,
      SyntaxKind::MdSymbol => {
        let Some(text) = next.token.text() else {
          return false;
        };
        if text == IStr::constant_star()
          || text == IStr::constant_underscore()
          || text == IStr::constant_double_star()
          || text == IStr::constant_triple_star()
          || text == IStr::constant_double_tilde()
          || text == IStr::constant_double_eq()
          || text == IStr::constant_double_percent()
        {
          return true;
        }
        // `![` starts a media embed
        if text == "!" {
          let second = self.lex_ctx.peek_md_nth(1, SKIP_NONE);
          return second.token.kind() == SyntaxKind::LBracket;
        }
        // `^ident` starts a block ID
        if text == "^" {
          return self.is_block_id_start(0);
        }
        false
      }
      _ => false,
    }
  }

  // Consume leading whitespace tokens and return the count
  fn consume_md_indent(&mut self, children: ScratchVec) -> usize {
    let mut count: usize = 0;
    while self.lex_ctx.peek_md(SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      self.advance_md(children, SKIP_NONE);
      count += 1;
    }
    count
  }

  // Return the offset of the first non-whitespace token at or after `offset`
  fn peek_md_past_whitespace_at(&mut self, offset: usize) -> usize {
    let mut position = offset;
    while self.lex_ctx.peek_md_nth(position, SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      position += 1;
    }
    position
  }

  // Check whether tokens at `offset` match the expected prefix
  fn peek_md_prefix_at(&mut self, offset: usize, flags: usize) -> Option<usize> {
    let expected_tokens = self.expr_ctx_stack.md_prefix_tokens().to_vec();
    let mut position = offset;
    for expected_token in &expected_tokens {
      let actual = self.lex_ctx.peek_md_nth(position, SKIP_NONE);
      if actual.token != *expected_token {
        if flags & MD_PREFIX_LAX != 0
          && expected_token.kind() == SyntaxKind::Whitespace
          && matches!(actual.token.kind(), SyntaxKind::Newline | SyntaxKind::Eof)
        {
          // Skip optional whitespace prefix tokens on blank lines,
          // but keep checking remaining non-whitespace tokens
          continue;
        }
        return None;
      }
      position += 1;
    }
    Some(position)
  }

  // Peek whether the next token is a newline followed by the expected prefix
  // Returns the offset after the matched prefix, or None if mismatch
  // INVARIANT: The next token must be a Newline
  fn peek_md_newline_and_prefix(&mut self, flags: usize) -> Option<usize> {
    debug_assert!(
      matches!(
        self.lex_ctx.peek_md(SKIP_NONE).token.kind(),
        SyntaxKind::Newline | SyntaxKind::Eof
      ),
      "[ParseCtx::peek_md_newline_and_prefix] Expected next token to be Newline"
    );
    self.peek_md_prefix_at(1, flags)
  }

  // Like peek_md_newline_and_prefix but skips blank lines first
  // Returns the offset after the matched prefix, or None if mismatch
  // INVARIANT: The next token must be a Newline
  fn peek_md_multinewline_and_prefix(&mut self, flags: usize) -> Option<usize> {
    debug_assert!(
      matches!(
        self.lex_ctx.peek_md(SKIP_NONE).token.kind(),
        SyntaxKind::Newline | SyntaxKind::Eof
      ),
      "[ParseCtx::peek_md_multinewline_and_prefix] Expected next token to be Newline"
    );
    let mut offset = 1;
    loop {
      let kind = self.lex_ctx.peek_md_nth(offset, SKIP_NONE).token.kind();
      if kind == SyntaxKind::Newline {
        offset += 1;
        continue;
      }
      // Skip prefix tokens on blank lines (e.g. bare `>` in blockquotes)
      if (kind == SyntaxKind::Whitespace || kind == SyntaxKind::MdSymbol)
        && let Some(past_prefix) = self.peek_md_prefix_at(offset, MD_PREFIX_LAX)
      {
        let after = self
          .lex_ctx
          .peek_md_nth(past_prefix, SKIP_NONE)
          .token
          .kind();
        if after == SyntaxKind::Newline {
          offset = past_prefix + 1;
          continue;
        }
      }
      break;
    }
    self.peek_md_prefix_at(offset, flags)
  }
}

// Block element start detection helpers
impl<S: Utf8Stream> ParseCtx<S> {
  // `---`, `***`, or `___` (3+ same char) followed by newline/eof
  fn is_horizontal_rule_start(&mut self, skip: usize) -> bool {
    let next = self.lex_ctx.peek_md(skip);
    if next.token.kind() != SyntaxKind::MdSymbol {
      return false;
    }
    let text: String = next.token.chars().collect();
    if text.len() < 3 {
      return false;
    }
    let first = text.chars().next().unwrap();
    if !matches!(first, '-' | '*' | '_') || !text.chars().all(|char| char == first) {
      return false;
    }
    let after = self.lex_ctx.peek_md_nth(1, skip).token.kind();
    matches!(after, SyntaxKind::Newline | SyntaxKind::Eof)
  }

  // WARNING: Prefix must be consumed already
  fn is_heading_start(&mut self, skip: usize) -> bool {
    let next = self.lex_ctx.peek_md(skip);
    next.token.kind() == SyntaxKind::MdSymbol && next.token.chars().all(|char| char == '#')
  }

  fn is_bullet_list_start(&mut self, skip: usize) -> bool {
    let next = self.lex_ctx.peek_md(skip);
    if next.token.kind() != SyntaxKind::MdSymbol {
      return false;
    }
    let Some(text) = next.token.text() else {
      return false;
    };
    // Must not skip whitespace here since we need to detect the space after the bullet
    let no_ws = skip & !SKIP_WS;
    (text == IStr::constant_dash()
      || text == IStr::constant_star()
      || text == IStr::constant_plus())
      && self.lex_ctx.peek_md_nth(1, no_ws).token.kind() == SyntaxKind::Whitespace
  }

  fn is_obsidian_callout_start(&mut self) -> bool {
    let mut offset = 1;
    if self.lex_ctx.peek_md_nth(offset, SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      offset += 1;
    }
    // [
    if self.lex_ctx.peek_md_nth(offset, SKIP_NONE).token.kind() != SyntaxKind::LBracket {
      return false;
    }
    offset += 1;
    // !
    let bang = &self.lex_ctx.peek_md_nth(offset, SKIP_NONE).token;
    if bang.kind() != SyntaxKind::MdSymbol || bang.text() != Some(IStr::constant_bang()) {
      return false;
    }
    offset += 1;
    // ident (callout type)
    if self.lex_ctx.peek_md_nth(offset, SKIP_NONE).token.kind() != SyntaxKind::Ident {
      return false;
    }
    offset += 1;
    // ]
    self.lex_ctx.peek_md_nth(offset, SKIP_NONE).token.kind() == SyntaxKind::RBracket
  }

  fn is_footnote_definition_start(&mut self, skip: usize) -> bool {
    if self.lex_ctx.peek_md(skip).token.kind() != SyntaxKind::LBracket {
      return false;
    }
    let second = &self.lex_ctx.peek_md_nth(1, skip).token;
    if second.kind() != SyntaxKind::MdSymbol || second.text() != Some(IStr::constant_caret()) {
      return false;
    }
    if !matches!(
      self.lex_ctx.peek_md_nth(2, skip).token.kind(),
      SyntaxKind::Ident | SyntaxKind::MdNumber
    ) {
      return false;
    }
    // Scan past multi-token label to find ]:
    let Some(rbracket_index) = self.scan_past_footnote_label(2) else {
      return false;
    };
    let colon = &self.lex_ctx.peek_md_nth(rbracket_index + 1, skip).token;
    colon.kind() == SyntaxKind::MdSymbol && colon.text() == Some(IStr::constant_colon())
  }

  fn is_link_reference_definition_start(&mut self, skip: usize) -> bool {
    if self.lex_ctx.peek_md(skip).token.kind() != SyntaxKind::LBracket {
      return false;
    }
    let mut index = 1;
    loop {
      let token = &self.lex_ctx.peek_md_nth(index, skip).token;
      match token.kind() {
        SyntaxKind::Newline | SyntaxKind::Eof => return false,
        SyntaxKind::RBracket => {
          let after = &self.lex_ctx.peek_md_nth(index + 1, skip).token;
          return after.kind() == SyntaxKind::MdSymbol
            && after.text() == Some(IStr::constant_colon());
        }
        _ => index += 1,
      }
    }
  }

  fn collect_md_tokens_while(&mut self, predicate: impl Fn(SyntaxKind) -> bool) -> Vec<GreenNode> {
    let collected = self.children_arena.new_frame();
    while predicate(self.lex_ctx.peek_md(SKIP_NONE).token.kind()) {
      self.advance_md(collected, SKIP_NONE);
    }
    let result = self.children_arena.slice(collected).to_vec();
    self.children_arena.finish(collected);
    result
  }

  fn is_ordered_list_start(&mut self, skip: usize) -> bool {
    let next = self.lex_ctx.peek_md(skip);
    if next.token.kind() != SyntaxKind::MdNumber {
      return false;
    }
    let dot = self.lex_ctx.peek_md_nth(1, skip);
    if !(dot.token.kind() == SyntaxKind::MdSymbol && dot.token.text() == Some(IStr::constant_dot()))
    {
      return false;
    }
    let after_dot = self.lex_ctx.peek_md_nth(2, skip).token.kind();
    matches!(
      after_dot,
      SyntaxKind::Whitespace | SyntaxKind::Newline | SyntaxKind::Eof
    )
  }

  fn is_blockquote_start(&mut self, skip: usize) -> bool {
    let next = self.lex_ctx.peek_md(skip);
    if next.token.kind() != SyntaxKind::MdSymbol {
      return false;
    }
    let text: String = next.token.chars().collect();
    text == ">"
      && !(self.lex_ctx.peek_md_nth(1, skip).token.kind() == SyntaxKind::MdSymbol
        && self
          .lex_ctx
          .peek_md_nth(1, skip)
          .token
          .chars()
          .collect::<String>()
          == "-")
  }

  fn is_table_start(&mut self, skip: usize) -> bool {
    // Skip leading whitespace since table rows can be indented
    let offset = self.peek_md_past_whitespace_at(0);
    let next = self.lex_ctx.peek_md_nth(offset, skip);
    next.token.kind() == SyntaxKind::MdSymbol && next.token.text() == Some(IStr::constant_pipe())
  }

  fn is_container_start(&mut self, skip: usize) -> bool {
    let next = self.lex_ctx.peek_md(skip);
    next.token.kind() == SyntaxKind::MdSymbol
      && next.token.text() == Some(IStr::constant_triple_colon())
  }

  /// Check if `:::` at `position` is a bare closing delimiter vs a nested container opening
  /// Closing `:::` is followed only by whitespace/newline/EOF
  /// Opening `:::` is followed by a label (Ident) or props (`{`)
  fn is_container_close_at(&mut self, position: usize) -> bool {
    let token = self.lex_ctx.peek_md_nth(position, SKIP_NONE);
    if token.token.kind() != SyntaxKind::MdSymbol
      || token.token.text() != Some(IStr::constant_triple_colon())
    {
      return false;
    }
    // Skip whitespace after `:::` to check for a label
    let mut position = position + 1;
    while self.lex_ctx.peek_md_nth(position, SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
      position += 1;
    }
    let after = self.lex_ctx.peek_md_nth(position, SKIP_NONE);
    !matches!(after.token.kind(), SyntaxKind::Ident | SyntaxKind::LBrace)
  }

  fn is_container_shorthand_start(&mut self, skip: usize) -> bool {
    self.lex_ctx.peek_md(skip).token.kind() == SyntaxKind::LBracket
      && self.lex_ctx.peek_md_nth(1, skip).token.kind() == SyntaxKind::LBracket
      && self.lex_ctx.peek_md_nth(2, skip).token.kind() == SyntaxKind::LBracket
  }

  fn is_media_block_start(&mut self, skip: usize) -> bool {
    let next = self.lex_ctx.peek_md(skip);
    if next.token.kind() != SyntaxKind::MdSymbol {
      return false;
    }
    next.token.text() == Some(IStr::constant_bang())
      && self.lex_ctx.peek_md_nth(1, skip).token.kind() == SyntaxKind::LBracket
  }

  fn is_code_or_math_block_start(&mut self, skip: usize) -> bool {
    let next = self.lex_ctx.peek_md(skip);
    matches!(
      next.token.kind(),
      SyntaxKind::CodeBlock | SyntaxKind::MathBlock
    )
  }

  // Check if token at a specific offset (using SKIP_NONE) starts a block element
  fn is_md_block_start_at(&mut self, offset: usize) -> bool {
    // Skip leading whitespace when inside a list item
    let mut offset = offset;
    if self.expr_ctx_stack.is_inside(|handler_ctx| {
      matches!(
        handler_ctx,
        ExprCtx::MdUnorderedListItem | ExprCtx::MdOrderedListItem { .. } | ExprCtx::MdTaskListItem
      )
    }) {
      while self.lex_ctx.peek_md_nth(offset, SKIP_NONE).token.kind() == SyntaxKind::Whitespace {
        offset += 1;
      }
    }

    let first = self.lex_ctx.peek_md_nth(offset, SKIP_NONE);
    match first.token.kind() {
      SyntaxKind::MdSymbol => {
        let text: String = first.token.chars().collect();
        if text.chars().all(|handler_ctx| handler_ctx == '#') {
          return true;
        }
        if matches!(text.as_str(), "-" | "*" | "+") {
          let next = self.lex_ctx.peek_md_nth(offset + 1, SKIP_NONE);
          return next.token.kind() == SyntaxKind::Whitespace;
        }
        if text == ">" {
          return true;
        }
        if text == "|" || text == ":::" {
          return true;
        }
        if text == "!" {
          let next = self.lex_ctx.peek_md_nth(offset + 1, SKIP_NONE);
          return next.token.kind() == SyntaxKind::LBracket;
        }
        if text == "===" {
          return self
            .expr_ctx_stack
            .is_inside(|handler_ctx| matches!(handler_ctx, ExprCtx::MdContainerBlock { .. }));
        }
        false
      }
      SyntaxKind::MdNumber => {
        let dot = self.lex_ctx.peek_md_nth(offset + 1, SKIP_NONE);
        dot.token.kind() == SyntaxKind::MdSymbol && dot.token.text() == Some(IStr::constant_dot())
      }
      SyntaxKind::LBracket => {
        let next = self.lex_ctx.peek_md_nth(offset + 1, SKIP_NONE);
        next.token.kind() == SyntaxKind::LBracket
      }
      SyntaxKind::CodeBlock | SyntaxKind::MathBlock => true,
      // Indented table row
      SyntaxKind::Whitespace => {
        let past_ws = self.peek_md_past_whitespace_at(offset);
        let after_ws = self.lex_ctx.peek_md_nth(past_ws, SKIP_NONE);
        after_ws.token.kind() == SyntaxKind::MdSymbol
          && after_ws.token.text() == Some(IStr::constant_pipe())
      }
      _ => false,
    }
  }
}
