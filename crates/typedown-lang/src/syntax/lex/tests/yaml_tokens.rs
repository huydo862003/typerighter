use super::{assert_tokens, lex_yaml};
use crate::syntax::syntax_kind::SyntaxKind;

/* operators */

// triple dash is emitted as a single YamlOp token
#[test]
fn yaml_triple_dash_should_emit_yaml_op() {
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

// colon is emitted as a Colon token
#[test]
fn yaml_colon_should_emit_colon_token() {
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

// bang immediately followed by alpha is a tag, emitted as YamlOp
#[test]
fn yaml_bang_alpha_should_emit_yaml_op_tag() {
  let tokens = lex_yaml("!string");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::YamlOp, "!string".to_string()));
}

// bang followed by equals is emitted as YamlOp
#[test]
fn yaml_bang_equals_should_emit_yaml_op() {
  let tokens = lex_yaml("!=");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::YamlOp, "!=".to_string()));
}

// arrow operator is emitted as YamlOp
#[test]
fn yaml_arrow_should_emit_yaml_op() {
  let tokens = lex_yaml("->");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::YamlOp, "->".to_string()));
}

// question mark after an ident is emitted as YamlOp
#[test]
fn yaml_question_mark_after_ident_should_emit_yaml_op() {
  let tokens = lex_yaml("string?");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "string".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::YamlOp, "?".to_string()));
}

/* identifiers and numbers */

// alphanumeric word is emitted as Ident
#[test]
fn yaml_word_should_emit_ident() {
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

// integer literal is emitted as Number
#[test]
fn yaml_integer_should_emit_number() {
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

// decimal literal is emitted as Number
#[test]
fn yaml_decimal_should_emit_number() {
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

// scientific notation literal is emitted as Number
#[test]
fn yaml_scientific_notation_should_emit_number() {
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

// trailing dot after digit is still a Number token
#[test]
fn yaml_trailing_dot_should_emit_number() {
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

// exponent sign with no digits produces an Error token
#[test]
fn yaml_missing_exponent_digits_should_emit_error() {
  let tokens = lex_yaml("2.5E+");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1].0, SyntaxKind::Error);
  assert_eq!(
    tokens.last().unwrap().0,
    SyntaxKind::Eof,
    "should end with Eof"
  );
}

/* comments */

// hash-prefixed line is emitted as YamlComment
#[test]
fn yaml_comment_should_emit_yaml_comment() {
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

/* whitespace and indentation */

// leading space on a non-empty line emits YamlIndent
#[test]
fn yaml_leading_space_before_token_should_emit_yaml_indent() {
  let tokens = lex_yaml(" a");
  assert_eq!(tokens[0].0, SyntaxKind::YamlIndent);
  assert_eq!(tokens[1], (SyntaxKind::Ident, "a".to_string()));
}

// leading space on a line before EOF emits Whitespace, not YamlIndent
#[test]
fn yaml_leading_space_before_eof_should_emit_whitespace() {
  let tokens = lex_yaml(" ");
  assert_eq!(tokens[0], (SyntaxKind::Whitespace, " ".to_string()));
}

// space between tokens on the same line emits Whitespace
#[test]
fn yaml_space_between_tokens_should_emit_whitespace() {
  let tokens = lex_yaml("a b");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "a".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::Ident, "b".to_string()));
}

// LF is emitted as Newline
#[test]
fn yaml_lf_should_emit_newline() {
  let tokens = lex_yaml("\n");
  assert_eq!(tokens[0], (SyntaxKind::Newline, "\n".to_string()));
}

// CRLF is emitted as a single Newline token
#[test]
fn yaml_crlf_should_emit_newline() {
  let tokens = lex_yaml("\r\n");
  assert_eq!(tokens[0], (SyntaxKind::Newline, "\r\n".to_string()));
}

/* bracket and punctuation tokens */

// bracket and punctuation chars each emit their own token
#[test]
fn yaml_brackets_and_punctuation_should_emit_individual_tokens() {
  let tokens = lex_yaml("[]{}(),");
  assert_eq!(tokens[1], (SyntaxKind::LBracket, "[".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::RBracket, "]".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::LBrace, "{".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::RBrace, "}".to_string()));
  assert_eq!(tokens[5], (SyntaxKind::LParen, "(".to_string()));
  assert_eq!(tokens[6], (SyntaxKind::RParen, ")".to_string()));
  assert_eq!(tokens[7], (SyntaxKind::Comma, ",".to_string()));
}

/* combined sequences */

// key-colon-string mapping produces the full token sequence
#[test]
fn yaml_mapping_line_should_emit_key_colon_string_tokens() {
  let tokens = lex_yaml("key: \"value\"");
  assert_eq!(tokens[0], (SyntaxKind::YamlIndent, "".to_string()));
  assert_eq!(tokens[1], (SyntaxKind::Ident, "key".to_string()));
  assert_eq!(tokens[2], (SyntaxKind::Colon, ":".to_string()));
  assert_eq!(tokens[3], (SyntaxKind::Whitespace, " ".to_string()));
  assert_eq!(tokens[4], (SyntaxKind::DqStrStart, "\"".to_string()));
  assert_eq!(tokens[5], (SyntaxKind::DqStrContent, "value".to_string()));
  assert_eq!(tokens[6], (SyntaxKind::DqStrEnd, "\"".to_string()));
}
