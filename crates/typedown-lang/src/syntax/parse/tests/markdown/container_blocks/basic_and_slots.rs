use super::super::*;

/* basic container blocks */

// Simple container block produces MdContainerBlock with label and slot
#[test]
fn parse_body_should_produce_container_block_for_triple_colon_syntax() {
  let tree = parse_body(
    r#"::: note
content
:::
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
    (MdContainerBlock
      ":::"
      " "
      "note"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      ":::")
    "\n"))"#
  );
}

// Container block with code block produces CodeBlock inside slot
#[test]
fn parse_body_should_produce_code_block_inside_container_slot() {
  let tree = parse_body(
    r#"::: note
```python
print('hi')
```
:::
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
    (MdContainerBlock
      ":::"
      " "
      "note"
      "\n"
      (MdContainerSlot
        (CodeBlock
          "```python\nprint('hi')\n```"))
      "\n"
      ":::")
    "\n"))"#
  );
}

// Container starting with slot separator produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_container_starting_with_slot_separator() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: tabs
=== one
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "a container may start with a slot separator, got: {diagnostics:?}"
  );
}

// Two back-to-back slot separators produce an empty slot between them without diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_consecutive_slot_separators() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: tabs
=== one
=== two
content
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "an empty slot between separators is allowed, got: {diagnostics:?}"
  );
}

/* container blocks with slots */

// Container with slot separators produces MdContainerSlot and MdContainerSlotSeparator nodes
#[test]
fn parse_body_should_produce_slot_separator_nodes_for_container_with_multiple_slots() {
  let tree = parse_body(
    r#"::: tabs
first
=== second
more
:::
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
    (MdContainerBlock
      ":::"
      " "
      "tabs"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "first")))
      "\n"
      (MdContainerSlotSeparator
        "==="
        " "
        "second"
        "\n")
      (MdContainerSlot
        (MdParagraph
          (MdText
            "more")))
      "\n"
      ":::")
    "\n"))"#
  );
}

// Trailing tokens after slot separator label report UnexpectedContainerSlotSeparatorToken
#[test]
fn parse_body_should_emit_unexpected_slot_separator_token_diagnostic_for_trailing_tokens() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: tabs
first
=== second extra
more
:::
"#,
  );
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic,
      TdDiagnostic {
        kind: TdDiagnosticKind::UnexpectedContainerSlotSeparatorToken,
        ..
      }
    )),
    "should report UnexpectedContainerSlotSeparatorToken, got: {diagnostics:?}"
  );
}

/* container blocks with titles */

// Container without props or slots uses plain tokens after label as title
#[test]
fn parse_body_should_produce_plain_title_tokens_inside_container_block_header() {
  let tree = parse_body(
    r#"::: note Plain Title
content
:::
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
    (MdContainerBlock
      ":::"
      " "
      "note"
      " "
      "Plain"
      " "
      "Title"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content")))
      "\n"
      ":::")
    "\n"))"#
  );
}

// Container with title and multi-line content produces no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_container_with_title_and_multiline_content() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: tip Current status
Design mockups are complete. Authentication is currently being implemented.
Integration tests are next in the queue once auth is merged.
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Multiple containers with titles produce no diagnostics
#[test]
fn parse_body_should_produce_no_diagnostics_for_multiple_containers_with_titles() {
  let (_, diagnostics) = parse_body_with_diagnostics(
    r#"::: details Architecture overview
Some content here.
:::

::: tip Current status
More content here.
:::
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "should produce no diagnostics, got: {diagnostics:?}"
  );
}

// Container with multi-word title produces all title tokens in block header
#[test]
fn parse_body_should_produce_container_block_with_multi_word_title_tokens() {
  let tree = parse_body(
    r#"::: details My Custom Title
content here
:::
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
    (MdContainerBlock
      ":::"
      " "
      "details"
      " "
      "My"
      " "
      "Custom"
      " "
      "Title"
      "\n"
      (MdContainerSlot
        (MdParagraph
          (MdText
            "content"
            " "
            "here")))
      "\n"
      ":::")
    "\n"))"#
  );
}

/* empty containers */

// Empty container produces MdContainerBlock with no slot
#[test]
fn parse_body_should_produce_container_block_without_slot_for_empty_container() {
  let tree = parse_body(
    r#"::: note
:::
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
    (MdContainerBlock
      ":::"
      " "
      "note"
      "\n"
      ":::")
    "\n"))"#
  );
}
