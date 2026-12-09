use super::{lex_markdown, lex_markdown_with_diagnostics};
use crate::syntax::diagnostic::*;
use crate::syntax::syntax_kind::SyntaxKind;

/* basic code block */

// triple-backtick fence emits a single CodeBlock token
#[test]
fn markdown_code_block_should_emit_code_block_token() {
  let tokens = lex_markdown(
    "```
code
```",
  );
  assert_eq!(
    tokens[0],
    (
      SyntaxKind::CodeBlock,
      "```
code
```"
        .to_string()
    )
  );
}

/* code block with fence annotations */

// line ranges in fence info string are accepted without diagnostics
#[test]
fn markdown_code_block_with_line_ranges_should_emit_code_block_token() {
  let tokens = lex_markdown(
    r#"```js{1,3,5-8}
code
```"#,
  );
  assert_eq!(
    tokens[0],
    (
      SyntaxKind::CodeBlock,
      r#"```js{1,3,5-8}
code
```"#
        .to_string()
    )
  );
}

// valid range annotation produces no diagnostics
#[test]
fn markdown_code_block_valid_range_should_produce_no_diagnostics() {
  let (_, diagnostics) = lex_markdown_with_diagnostics(
    r#"```js{1,3}
code
```"#,
  );
  assert!(
    diagnostics.is_empty(),
    "valid range should have no diagnostics: {diagnostics:?}"
  );
}

// title prop with quoted value is accepted without diagnostics
#[test]
fn markdown_code_block_title_prop_should_produce_no_diagnostics() {
  let (tokens, diagnostics) = lex_markdown_with_diagnostics(
    "```js{title=\"foo.ts\"}
code
```",
  );
  assert_eq!(tokens[0].0, SyntaxKind::CodeBlock);
  assert!(
    diagnostics.is_empty(),
    "title prop should not produce diagnostics: {diagnostics:?}",
  );
}

// line-numbers flag without value is accepted without diagnostics
#[test]
fn markdown_code_block_line_numbers_flag_should_produce_no_diagnostics() {
  let (tokens, diagnostics) = lex_markdown_with_diagnostics(
    "```js{line-numbers}
code
```",
  );
  assert_eq!(tokens[0].0, SyntaxKind::CodeBlock);
  assert!(
    diagnostics.is_empty(),
    "line-numbers flag should not produce diagnostics: {diagnostics:?}",
  );
}

// mixed ranges, title, and line-numbers in one fence is accepted without diagnostics
#[test]
fn markdown_code_block_mixed_annotations_should_produce_no_diagnostics() {
  let (tokens, diagnostics) = lex_markdown_with_diagnostics(
    "```js{1,3 title=\"foo.ts\" line-numbers}
code
```",
  );
  assert_eq!(tokens[0].0, SyntaxKind::CodeBlock);
  assert!(
    diagnostics.is_empty(),
    "mixed ranges and props should not produce diagnostics: {diagnostics:?}",
  );
}

// unquoted title value is accepted without diagnostics
#[test]
fn markdown_code_block_unquoted_title_should_produce_no_diagnostics() {
  let (tokens, diagnostics) = lex_markdown_with_diagnostics(
    "```js{title=foo.ts}
code
```",
  );
  assert_eq!(tokens[0].0, SyntaxKind::CodeBlock);
  assert!(
    diagnostics.is_empty(),
    "unquoted title should not produce diagnostics: {diagnostics:?}",
  );
}

/* invalid code block annotations */

// unknown prop name produces an InvalidCodeRangeIndicator diagnostic
#[test]
fn markdown_code_block_unknown_prop_should_emit_invalid_range_diagnostic() {
  let (tokens, diagnostics) = lex_markdown_with_diagnostics(
    "```js{unknown=value}
code
```",
  );
  assert_eq!(tokens[0].0, SyntaxKind::CodeBlock);
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::InvalidCodeRangeIndicator,
        ..
      }
    )),
    "unknown prop should produce diagnostic: {diagnostics:?}",
  );
}

// unclosed range bracket produces an InvalidCodeRangeIndicator diagnostic
#[test]
fn markdown_code_block_unclosed_range_should_emit_invalid_range_diagnostic() {
  let (tokens, diagnostics) = lex_markdown_with_diagnostics(
    "```js{1,3
code
```",
  );
  assert_eq!(tokens[0].0, SyntaxKind::CodeBlock);
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::InvalidCodeRangeIndicator,
        ..
      }
    )),
    "should have InvalidCodeRangeIndicator: {diagnostics:?}",
  );
}
