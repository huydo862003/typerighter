use super::{assert_tokens, lex_yaml};
use crate::syntax::syntax_kind::SyntaxKind;

#[test]
fn yaml_triple_dash() {
  let tokens = lex_yaml("---");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::YamlOp, "---"),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_colon() {
  let tokens = lex_yaml(":");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::Colon, ":"),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_ident() {
  let tokens = lex_yaml("hello_world");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::Ident, "hello_world"),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_number_integer() {
  let tokens = lex_yaml("42");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::Number, "42"),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_number_decimal() {
  let tokens = lex_yaml("3.14");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::Number, "3.14"),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_number_scientific() {
  let tokens = lex_yaml("2.5e10");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::Number, "2.5e10"),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_number_trailing_dot() {
  let tokens = lex_yaml("1.");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::Number, "1."),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_number_missing_exponent_digits() {
  let tokens = lex_yaml("2.5E+");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1].0, SyntaxKind::Error);
  assert_eq!(
    tokens.last().unwrap().0,
    SyntaxKind::Eof,
    "should end with Eof"
  );
}
#[test]
fn yaml_comment() {
  let tokens = lex_yaml("# this is a comment");
  assert_tokens(
    &tokens,
    &[
      (SyntaxKind::YamlIndent, ""),
      (SyntaxKind::YamlComment, "# this is a comment"),
      (SyntaxKind::Eof, ""),
    ],
  );
}
#[test]
fn yaml_indent() {
  // Leading space on a non-empty line emits YamlIndent
  let tokens = lex_yaml(" a");
  assert_eq!(tokens[0].0, SyntaxKind::YamlIndent);
  assert_eq!(tokens[1], (SyntaxKind::Ident, "a".to_string()));
}
#[test]
fn yaml_empty_line_no_indent() {
  // Leading space on an empty line (before EOF) emits Whitespace, not YamlIndent
  let tokens = lex_yaml(" ");
  assert_eq!(tokens[0], (SyntaxKind::Whitespace, " ".to_string()));
}
#[test]
fn yaml_whitespace_after_token() {
  // Whitespace after a token emits Whitespace
  let tokens = lex_yaml("a b");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "a".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::Ident, "b".to_string()));
}
#[test]
fn yaml_newline() {
  let tokens = lex_yaml("\n");
  assert_eq!(tokens[0], (SyntaxKind::Newline, "\n".to_string()));
}
#[test]
fn yaml_crlf() {
  let tokens = lex_yaml("\r\n");
  assert_eq!(tokens[0], (SyntaxKind::Newline, "\r\n".to_string()));
}
#[test]
fn yaml_bang_op() {
  // ! immediately followed by alpha is a tag, emitted as a single YamlOp
  let tokens = lex_yaml("!string");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::YamlOp, "!string".to_string()));
}
#[test]
fn yaml_bang_equals_op() {
  let tokens = lex_yaml("!=");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::YamlOp, "!=".to_string()));
}
#[test]
fn yaml_arrow_op() {
  let tokens = lex_yaml("->");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::YamlOp, "->".to_string()));
}
#[test]
fn yaml_question_mark_op() {
  let tokens = lex_yaml("string?");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "string".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::YamlOp, "?".to_string()));
}
#[test]
fn yaml_brackets() {
  let tokens = lex_yaml("[]{}(),");
  assert_eq!(tokens[1], (SyntaxKind::LBracket, "[".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::RBracket, "]".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::LBrace, "{".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::RBrace, "}".to_string()));
  assert_eq!(tokens[5], (SyntaxKind::LParen, "(".to_string()));
  assert_eq!(tokens[6], (SyntaxKind::RParen, ")".to_string()));
  assert_eq!(tokens[7], (SyntaxKind::Comma, ",".to_string()));
}
#[test]
fn yaml_mapping_line() {
  let tokens = lex_yaml("key: \"value\"");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "key".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Colon, ":".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[5], (SyntaxKind::DqStrContent, "value".to_string()));
  assert_eq!(tokens[6], (SyntaxKind::DqStrEnd, "\"".to_string()));
}
