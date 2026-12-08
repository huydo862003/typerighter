use crate::tests::utils::typecheck::{typecheck_file, typecheck_inline_vault_spans};

/* function calls */

#[test]
// providing more args than params emits wrong-arg-count
fn typecheck_should_flag_call_with_too_many_args() {
  let input = "call_too_many_args.td";
  let expected_output = r#"[wrong-arg-count] Wrong number of arguments: expected 0, got 1"#;
  let output = typecheck_file("typecheck/my_vault", input);
  assert_eq!(output, expected_output);
}

/* fref diagnostic span */

#[test]
// WrongArgCount diagnostic from fref() highlights the call expression, not the file start
fn typecheck_should_highlight_fref_call_span_for_wrong_arg_count() {
  let source = r#"---
_type: Person
name: fref()
---
"#;
  let expected_output = r#"[wrong-arg-count] 23..30 " fref()": Wrong number of arguments: expected 1, got 0
[field-typ-mismatch] 23..30 " fref()": Field 'name' type mismatch: expected string"#;
  let output = typecheck_inline_vault_spans(
    vec![
      (
        "typedown.yaml",
        r#"version: "1"
vault:
  root_dir: "."
"#,
      ),
      (
        "_types/Person.td",
        r#"---
_type: schema
properties:
  name:
    type: string
---
"#,
      ),
      ("test.td", source),
    ],
    "test.td",
  );
  assert_eq!(output, expected_output);
}
