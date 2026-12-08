use super::super::*;

/* inline code */

// Inline code produces InlineCode node
#[test]
fn parse_body_should_produce_inline_code_node_for_backtick_code() {
  let tree = parse_body(
    r#"`code`
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdParagraph
      (InlineCode
        "`code`"))
    "\n"))"#
  );
}

// Inline code with braces object produces no diagnostics
#[test]
fn parse_body_should_produce_inline_code_with_braces_without_diagnostics() {
  let (tree, diagnostics) = parse_body_with_diagnostics(
    r#"`{ a: b }`
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdParagraph
      (InlineCode
        "`{ a: b }`"))
    "\n"))"#
  );
  assert_eq!(diagnostics, &[] as &[TdDiagnostic]);
}

// Inline code with range-like braces produces no diagnostics
#[test]
fn parse_body_should_not_emit_diagnostics_for_inline_code_with_range_braces() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r"`a{1,3}`
",
  );
  assert_eq!(diagnostics, &[] as &[TdDiagnostic]);
}

// Inline code with JSON object produces no diagnostics
#[test]
fn parse_body_should_not_emit_diagnostics_for_inline_code_with_json_object() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"`{"key": "value"}`
"#,
  );
  assert_eq!(diagnostics, &[] as &[TdDiagnostic]);
}

/* interpolation and math */

// Interpolation in paragraph produces InterpFragment node
#[test]
fn parse_body_should_produce_interp_fragment_in_paragraph() {
  let tree = parse_body(
    r#"hello ${name} world
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdParagraph
      (MdText
        "hello"
        " ")
      (InterpFragment
        "${"
        (IdentLit
          "name")
        "}")
      (MdText
        " "
        "world"))
    "\n"))"#
  );
}

// Inline math produces InlineMath node
#[test]
fn parse_body_should_produce_inline_math_node_for_dollar_delimited_math() {
  let tree = parse_body(
    r#"the formula $E=mc^2$ is
"#,
  );
  assert_eq!(
    tree,
    r#"(SourceFile
  (YamlFrontmatter
    ""
    "---"
    "\n"
    ""
    "---"
    "\n")
  (MdBody
    (MdParagraph
      (MdText
        "the"
        " "
        "formula"
        " ")
      (InlineMath
        "$E=mc^2$")
      (MdText
        " "
        "is"))
    "\n"))"#
  );
}

// $$ math block does not trigger missing-heading-space diagnostic
#[test]
fn parse_body_should_not_emit_missing_space_diagnostic_for_math_block() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"$$
x + y
$$
"#,
  );
  let heading_diagnostics: Vec<_> = diagnostics
    .iter()
    .filter(|diagnostic| {
      matches!(
        diagnostic,
        TdDiagnostic {
          kind: TdDiagnosticKind::MissingRequiredSpace,
          ..
        }
      )
    })
    .collect();
  assert!(
    heading_diagnostics.is_empty(),
    "$$ should not trigger missing-heading-space, got: {:?}",
    heading_diagnostics
  );
}

// Bold colon before decimal does not emit missing-space diagnostic
#[test]
fn parse_body_should_not_emit_missing_space_for_bold_colon_before_decimal() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"- **Flattened:** 1.3s, **2.4x speedup**
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "expected no diagnostics, got: {:?}",
    diagnostics
  );
}
