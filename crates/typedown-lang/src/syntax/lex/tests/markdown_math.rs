use super::{lex_markdown, lex_markdown_with_diagnostics};
use crate::syntax::syntax_kind::SyntaxKind;

#[test]
fn md_inline_math() {
  let tokens = lex_markdown("$E = mc^2$");
  assert_eq!(
    tokens[0],
    (SyntaxKind::InlineMath, "$E = mc^2$".to_string())
  );
}
#[test]
fn md_math_block() {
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
#[test]
fn md_math_block_triple_dollar() {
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
#[test]
fn md_inline_math_double_dollar() {
  // $$ without newline is inline math
  let tokens = lex_markdown("$$x + y$$");
  assert_eq!(tokens.len(), 2);
  assert_eq!(tokens[0], (SyntaxKind::InlineMath, "$$x + y$$".to_string()));
}
#[test]
fn md_dollar_inside_double_dollar() {
  // $ inside $$ is literal
  let tokens = lex_markdown("$$x = $100$$");
  assert_eq!(tokens.len(), 2);
  assert_eq!(
    tokens[0],
    (SyntaxKind::InlineMath, "$$x = $100$$".to_string())
  );
}
#[test]
fn md_unterminated_math() {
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
