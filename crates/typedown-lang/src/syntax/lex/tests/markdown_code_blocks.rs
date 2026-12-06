use super::{lex_markdown, lex_markdown_with_diagnostics};
use crate::syntax::diagnostic::*;
use crate::syntax::syntax_kind::SyntaxKind;

#[test]
fn md_code_block() {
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
#[test]
fn md_code_block_with_line_ranges() {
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
#[test]
fn md_code_block_with_ranges_no_diagnostics() {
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
#[test]
fn md_code_block_title_prop_accepted() {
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
#[test]
fn md_code_block_line_numbers_flag_accepted() {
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
#[test]
fn md_code_block_mixed_ranges_and_props() {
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
#[test]
fn md_code_block_title_unquoted_accepted() {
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
#[test]
fn md_code_block_unknown_prop_rejected() {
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
#[test]
fn md_code_block_unclosed_range() {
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
