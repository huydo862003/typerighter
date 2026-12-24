use super::*;
use crate::syntax::ast::SourceFile;
use crate::syntax::red::RedNode;
use crate::tests::utils::parse::parse;

fn lint(source: &str) -> Vec<TdDiagnostic> {
  let (green, _) = parse(source);
  let red = RedNode::from_green(0, green);
  let file = SourceFile::cast(red).expect("should parse as SourceFile");
  let body = file.body().expect("should have a body");
  lint_markdown(&body)
}

fn codes(diagnostics: &[TdDiagnostic]) -> Vec<&str> {
  diagnostics
    .iter()
    .map(|diagnostic| diagnostic.code_str())
    .collect()
}

/* alt text */

// Image without alt text produces missing-alt-text
#[test]
fn lint_missing_alt_text_should_warn() {
  let diagnostics = lint(
    r#"---
---
![](image.png)
"#,
  );
  assert!(codes(&diagnostics).contains(&"missing-alt-text"));
}

// Image with alt text does not produce missing-alt-text
#[test]
fn lint_image_with_alt_text_should_not_warn() {
  let diagnostics = lint(
    r#"---
---
![A cat](cat.png)
"#,
  );
  assert!(!codes(&diagnostics).contains(&"missing-alt-text"));
}

/* link text */

// Generic link text like "click here" produces generic-link-text
#[test]
fn lint_generic_link_text_should_warn() {
  let diagnostics = lint(
    r#"---
---
[click here](https://example.com)
"#,
  );
  assert!(codes(&diagnostics).contains(&"generic-link-text"));
}

// Descriptive link text does not produce generic-link-text
#[test]
fn lint_descriptive_link_text_should_not_warn() {
  let diagnostics = lint(
    r#"---
---
[the full documentation](https://example.com)
"#,
  );
  assert!(!codes(&diagnostics).contains(&"generic-link-text"));
}

/* headings */

// Two h1 headings produce multiple-h1
#[test]
fn lint_multiple_h1_should_warn() {
  let diagnostics = lint(
    r#"---
---
# First

# Second
"#,
  );
  assert!(codes(&diagnostics).contains(&"multiple-h1"));
}

// Single h1 with an h2 does not produce multiple-h1
#[test]
fn lint_single_h1_should_not_warn() {
  let diagnostics = lint(
    r#"---
---
# Title

## Section
"#,
  );
  assert!(!codes(&diagnostics).contains(&"multiple-h1"));
}

// Two headings with the same text produce duplicate-heading
#[test]
fn lint_duplicate_headings_should_warn() {
  let diagnostics = lint(
    r#"---
---
## Summary

Text.

## Summary
"#,
  );
  assert!(codes(&diagnostics).contains(&"duplicate-heading"));
}

// Headings with distinct text do not produce duplicate-heading
#[test]
fn lint_unique_headings_should_not_warn() {
  let diagnostics = lint(
    r#"---
---
## Overview

## Details
"#,
  );
  assert!(!codes(&diagnostics).contains(&"duplicate-heading"));
}

// Heading without space after hashes produces heading-missing-space
#[test]
fn lint_heading_missing_space_should_warn() {
  let diagnostics = lint(
    r#"---
---
##Heading
"#,
  );
  assert!(codes(&diagnostics).contains(&"heading-missing-space"));
}

/* trailing whitespace */

// Trailing spaces at end of line produce trailing-whitespace
#[test]
fn lint_trailing_whitespace_should_warn() {
  let diagnostics = lint("---\n---\nHello   \n");
  assert!(codes(&diagnostics).contains(&"trailing-whitespace"));
}

// No trailing spaces does not produce trailing-whitespace
#[test]
fn lint_no_trailing_whitespace_should_not_warn() {
  let diagnostics = lint(
    r#"---
---
Hello
"#,
  );
  assert!(!codes(&diagnostics).contains(&"trailing-whitespace"));
}

/* block blank lines */

// Adjacent heading after text without blank line produces block-blank-line
#[test]
fn lint_heading_missing_blank_line_should_warn() {
  let diagnostics = lint(
    r#"---
---
Some text.
## Heading
"#,
  );
  assert!(codes(&diagnostics).contains(&"block-blank-line"));
}

// List followed by paragraph without blank line produces block-blank-line
#[test]
fn lint_list_then_paragraph_missing_blank_line_should_warn() {
  let diagnostics = lint(
    r#"---
---
- Item one
- Item two
Some text.
"#,
  );
  assert!(codes(&diagnostics).contains(&"block-blank-line"));
}

// Paragraph followed by list without blank line produces block-blank-line
#[test]
fn lint_paragraph_then_list_missing_blank_line_should_warn() {
  let diagnostics = lint(
    r#"---
---
Some text.
- Item one
"#,
  );
  assert!(codes(&diagnostics).contains(&"block-blank-line"));
}

// Blocks separated by blank lines do not produce block-blank-line
#[test]
fn lint_blocks_with_blank_lines_should_not_warn() {
  let diagnostics = lint(
    r#"---
---
Some text.

- Item one

More text.
"#,
  );
  assert!(!codes(&diagnostics).contains(&"block-blank-line"));
}

/* consecutive blank lines */

// Three consecutive blank lines produce consecutive-blank-lines
#[test]
fn lint_consecutive_blank_lines_should_warn() {
  let diagnostics = lint(
    r#"---
---
First.



Second.
"#,
  );
  assert!(codes(&diagnostics).contains(&"consecutive-blank-lines"));
}

// First heading after frontmatter does not need a preceding blank line
#[test]
fn lint_heading_after_frontmatter_should_not_warn_about_blank_line() {
  let diagnostics = lint(
    r#"---
---

# Heading

Some text.
"#,
  );
  assert!(!codes(&diagnostics).contains(&"block-blank-line"));
}

/* frontmatter blank line */

// Content immediately after frontmatter without blank line produces blank-line-after-frontmatter
#[test]
fn lint_blank_line_after_frontmatter_missing_should_warn() {
  let diagnostics = lint(
    r#"---
---
## Heading
"#,
  );
  assert!(codes(&diagnostics).contains(&"blank-line-after-frontmatter"));
}

// Content after frontmatter with blank line does not produce blank-line-after-frontmatter
#[test]
fn lint_blank_line_after_frontmatter_present_should_not_warn() {
  let diagnostics = lint(
    r#"---
---

## Heading
"#,
  );
  assert!(!codes(&diagnostics).contains(&"blank-line-after-frontmatter"));
}

/* clean file */

// Well-formed file produces no diagnostics
#[test]
fn lint_clean_file_should_produce_no_diagnostics() {
  let diagnostics = lint(
    r#"---
---

## Heading

Some text.
"#,
  );
  assert!(
    diagnostics.is_empty(),
    "unexpected warnings: {:?}",
    codes(&diagnostics)
  );
}

/* link reference definitions */

// Adjacent link reference definitions do not require blank lines between them
#[test]
fn lint_adjacent_link_reference_definitions_should_not_warn_about_blank_line() {
  let diagnostics = lint(
    r#"---
---

See [a][a] and [b][b].

[a]: https://example.com
[b]: https://example.org
"#,
  );
  assert!(!codes(&diagnostics).contains(&"block-blank-line"));
}

/* list indentation */

// Extra indent beyond marker width produces list-item-indentation
#[test]
fn lint_extra_indent_under_ordered_list_should_warn() {
  let diagnostics = lint(
    r#"---
---

1. item
      - nested
"#,
  );
  assert!(codes(&diagnostics).contains(&"list-item-indentation"));
}

// Correct indent under ordered list does not warn
#[test]
fn lint_correct_indent_under_ordered_list_should_not_warn() {
  let diagnostics = lint(
    r#"---
---

1. item
   - nested
"#,
  );
  assert!(
    !codes(&diagnostics).contains(&"list-item-indentation"),
    "got: {:?}",
    codes(&diagnostics)
  );
}

// Extra indent under bullet list produces list-item-indentation
#[test]
fn lint_extra_indent_under_bullet_list_should_warn() {
  let diagnostics = lint(
    r#"---
---

- item
     - nested
"#,
  );
  assert!(codes(&diagnostics).contains(&"list-item-indentation"));
}

// Correct indent under bullet list does not warn
#[test]
fn lint_correct_indent_under_bullet_list_should_not_warn() {
  let diagnostics = lint(
    r#"---
---

- item
  - nested
"#,
  );
  assert!(
    !codes(&diagnostics).contains(&"list-item-indentation"),
    "got: {:?}",
    codes(&diagnostics)
  );
}

// Three-level nesting with correct indent does not warn
#[test]
fn lint_three_level_nesting_correct_indent_should_not_warn() {
  let diagnostics = lint(
    r#"---
---

- level one
  1. level two
     - level three
"#,
  );
  assert!(
    !codes(&diagnostics).contains(&"list-item-indentation"),
    "got: {:?}",
    codes(&diagnostics)
  );
}
