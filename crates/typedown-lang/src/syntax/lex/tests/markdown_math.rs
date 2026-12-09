use super::{lex_markdown, lex_markdown_with_diagnostics};
use crate::syntax::syntax_kind::SyntaxKind;

/* inline math */

// single-dollar delimited expression emits InlineMath
#[test]
fn markdown_inline_math_should_emit_inline_math_token() {
  let tokens = lex_markdown("$E = mc^2$");
  assert_eq!(
    tokens[0],
    (SyntaxKind::InlineMath, "$E = mc^2$".to_string())
  );
}

// double-dollar without newline is treated as inline math
#[test]
fn markdown_double_dollar_inline_should_emit_inline_math_token() {
  let tokens = lex_markdown("$$x + y$$");
  assert_eq!(tokens.len(), 2);
  assert_eq!(tokens[0], (SyntaxKind::InlineMath, "$$x + y$$".to_string()));
}

// dollar sign inside double-dollar delimiters is treated as literal
#[test]
fn markdown_dollar_inside_double_dollar_should_be_literal() {
  let tokens = lex_markdown("$$x = $100$$");
  assert_eq!(tokens.len(), 2);
  assert_eq!(
    tokens[0],
    (SyntaxKind::InlineMath, "$$x = $100$$".to_string())
  );
}

// unterminated inline math emits Error and a diagnostic
#[test]
fn markdown_unterminated_inline_math_should_emit_error_and_diagnostic() {
  let (tokens, diagnostics) = lex_markdown_with_diagnostics("$hello");
  assert_eq!(tokens[0].0, SyntaxKind::Error);
  assert_eq!(
    tokens.last().unwrap().0,
    SyntaxKind::Eof,
    "should end with Eof"
  );
  assert!(
    !diagnostics.is_empty(),
    "unterminated math should produce diagnostics"
  );
}

/* math blocks */

// double-dollar with newline emits a MathBlock token
#[test]
fn markdown_math_block_should_emit_math_block_token() {
  let tokens = lex_markdown(
    "$$
x + y
$$",
  );
  assert_eq!(tokens.len(), 2); // MathBlock + Eof
  assert_eq!(
    tokens[0],
    (
      SyntaxKind::MathBlock,
      r#"$$
x + y
$$"#
        .to_string()
    )
  );
}

// triple-dollar fence also emits a MathBlock token
#[test]
fn markdown_triple_dollar_math_block_should_emit_math_block_token() {
  let tokens = lex_markdown(
    "$$$
x + y
$$$",
  );
  assert_eq!(tokens.len(), 2);
  assert_eq!(
    tokens[0],
    (
      SyntaxKind::MathBlock,
      r#"$$$
x + y
$$$"#
        .to_string()
    )
  );
}
