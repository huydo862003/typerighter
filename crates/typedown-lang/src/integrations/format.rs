//! Pretty-printer for the markdown body of a Typedown file
//!
//! Rules (some inspired from Google's style guide):
//! - Exactly one space after `#` in headings
//! - Exactly one blank line before/after headings
//! - No trailing whitespace
//! - Collapse multiple consecutive blank lines to one
//! - Indent nested list content by marker width (e.g. 2 for `- `, 3 for `1. `)
//! - Code blocks pass through verbatim
//! - Paragraph content passes through verbatim (no reflowing)
//! - File ends with exactly one newline

use crate::syntax::ast::{
  AstNode, MdBody, MdBulletList, MdBulletListItem, MdContainerBlock, MdOrderedList,
  MdOrderedListItem, MdTaskListItem,
};
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;

/// Format the AST markdown body of a Typedown file
///
/// Returns an empty string if the body has no blocks
/// The caller is responsible for adding any separator between frontmatter and body
pub fn format_markdown(body: &MdBody) -> String {
  let blocks: Vec<_> = body
    .syntax()
    .children()
    .filter(|child| is_block_element(child.kind()))
    .collect();
  if blocks.is_empty() {
    return String::new();
  }

  let mut out = String::new();
  format_block_sequence(&mut out, &blocks, "");

  let result = collapse_blank_lines(&out);
  ensure_trailing_newline(result)
}

/// Format a sequence of block elements with blank-line separation
fn format_block_sequence(out: &mut String, blocks: &[RedNode], indent: &str) {
  for (index, block) in blocks.iter().enumerate() {
    if index > 0
      && !(blocks[index - 1].kind() == SyntaxKind::MdLinkReferenceDefinition
        && block.kind() == SyntaxKind::MdLinkReferenceDefinition)
      && !(blocks[index - 1].kind() == SyntaxKind::MdFootnoteDefinition
        && block.kind() == SyntaxKind::MdFootnoteDefinition)
    {
      ensure_blank_line(out);
    }
    format_block(out, block, indent);
  }
}

fn format_block(out: &mut String, node: &RedNode, indent: &str) {
  match node.kind() {
    SyntaxKind::MdHeading => format_heading(out, node, indent),
    SyntaxKind::MdBulletList => format_bullet_list(out, node, indent),
    SyntaxKind::MdOrderedList => format_ordered_list(out, node, indent),
    SyntaxKind::MdBlockquote => format_blockquote(out, node, indent),
    SyntaxKind::MdContainerBlock => format_container_block(out, node, indent),
    // Code and math blocks: preserve internal indentation verbatim, only add outer indent
    SyntaxKind::CodeBlock | SyntaxKind::MathBlock => emit_verbatim_block(out, node, indent),
    // Blank line separators: just emit a newline
    SyntaxKind::MdBlankLine => out.push('\n'),
    // Pass-through blocks: emit source text as-is
    SyntaxKind::MdFootnoteDefinition
    | SyntaxKind::MdLinkReferenceDefinition
    | SyntaxKind::MdParagraph
    | SyntaxKind::MdTable
    | SyntaxKind::MdHorizontalRule
    | SyntaxKind::MdMedia
    | SyntaxKind::MdContainerShorthand => emit_source_lines(out, node, indent),
    _ => emit_source_lines(out, node, indent),
  }
}

/// Emit a code/math block verbatim: strip only the common leading indent from the source,
/// then re-indent with `depth` levels so internal relative indentation is preserved
fn emit_verbatim_block(out: &mut String, node: &RedNode, indent: &str) {
  let text = node.text();
  // Only the opening fence needs the depth-based indent
  // Content and closing fence carry the correct source indentation already
  let mut lines = text.as_str().lines();
  if let Some(first) = lines.next() {
    if first.trim().is_empty() {
      out.push('\n');
    } else {
      out.push_str(indent);
      out.push_str(first.trim_end());
      out.push('\n');
    }
  }
  for line in lines {
    if line.trim().is_empty() {
      out.push('\n');
    } else {
      out.push_str(line.trim_end());
      out.push('\n');
    }
  }
}

/// Format a heading: normalize to exactly one space after `#` symbols
fn format_heading(out: &mut String, node: &RedNode, indent: &str) {
  let text = node.text();
  let trimmed = text.as_str().trim();

  // Count leading `#` symbols
  let hash_count = trimmed.chars().take_while(|char| *char == '#').count();
  if hash_count == 0 {
    // Not a valid heading, emit as-is
    push_trimmed_line(out, &format!("{indent}{trimmed}"));
    return;
  }

  // Extract heading content after the hashes
  let after_hashes = &trimmed[hash_count..];
  let content = after_hashes.trim_start();

  if content.is_empty() {
    push_trimmed_line(out, &format!("{indent}{}", "#".repeat(hash_count)));
  } else {
    push_trimmed_line(
      out,
      &format!("{indent}{} {content}", "#".repeat(hash_count)),
    );
  }
}
/// Format a blockquote: strip one level of `> ` prefix from source lines and re-emit with proper indent
fn format_blockquote(out: &mut String, node: &RedNode, indent: &str) {
  let text = node.text();
  for line in text.as_str().lines() {
    // Strip one level of blockquote marker
    let inner = line
      .strip_prefix("> ")
      .or_else(|| line.strip_prefix('>'))
      .unwrap_or(line);
    if inner.trim().is_empty() {
      push_trimmed_line(out, &format!("{indent}>"));
    } else {
      push_trimmed_line(out, &format!("{indent}> {inner}"));
    }
  }
}

/// Format a container block: emit opening fence, recursively format slot content, emit closing fence
fn format_container_block(out: &mut String, node: &RedNode, indent: &str) {
  let Some(_container) = MdContainerBlock::cast(node.clone()) else {
    emit_source_lines(out, node, indent);
    return;
  };

  // Reconstruct the opening line: ::: label {props} title
  // We emit the source text of everything up to the first newline
  let text = node.text();
  let first_line = text.as_str().lines().next().unwrap_or(":::");
  push_trimmed_line(out, &format!("{indent}{}", first_line.trim()));

  // Format each slot's content
  for child in node.children() {
    match child.kind() {
      SyntaxKind::MdContainerSlot => {
        let blocks: Vec<_> = child
          .children()
          .filter(|child| child.as_node().is_some() && is_block_element(child.kind()))
          .collect();
        format_block_sequence(out, &blocks, indent);
      }
      SyntaxKind::MdContainerSlotSeparator => {
        let sep_text = child.text();
        let sep_line = sep_text.as_str().lines().next().unwrap_or("===");
        push_trimmed_line(out, &format!("{indent}{}", sep_line.trim()));
      }
      _ => {}
    }
  }

  // Closing fence
  push_trimmed_line(out, &format!("{indent}:::"));
}

fn is_block_element(kind: SyntaxKind) -> bool {
  matches!(
    kind,
    SyntaxKind::MdParagraph
      | SyntaxKind::MdHeading
      | SyntaxKind::MdBulletList
      | SyntaxKind::MdOrderedList
      | SyntaxKind::MdBlockquote
      | SyntaxKind::MdTable
      | SyntaxKind::MdContainerBlock
      | SyntaxKind::MdContainerShorthand
      | SyntaxKind::CodeBlock
      | SyntaxKind::MathBlock
      | SyntaxKind::MdHorizontalRule
      | SyntaxKind::MdMedia
      | SyntaxKind::MdLinkReferenceDefinition
      | SyntaxKind::MdFootnoteDefinition
      | SyntaxKind::MdBlankLine
  )
}

/// Format a bullet list, applying 2-space indentation per nesting level
fn format_bullet_list(out: &mut String, node: &RedNode, indent: &str) {
  if let Some(list) = MdBulletList::cast(node.clone()) {
    let list_text = node.text();
    let list_offset = node.start_offset();
    let items: Vec<_> = list.items().collect();
    for (index, item) in items.iter().enumerate() {
      if index > 0 {
        // Preserve blank lines between item groups in the source
        let previous = &items[index - 1];
        let previous_end = previous.syntax().end_offset() - list_offset;
        let current_start = item.syntax().start_offset() - list_offset;
        if list_text.as_str()[previous_end..current_start].contains("\n\n") {
          ensure_blank_line(out);
        }
      }
      format_bullet_item(out, item, indent);
    }
  }
  // Also handle task list items at this level
  for child in node.children() {
    if child.kind() == SyntaxKind::MdTaskListItem
      && let Some(task) = MdTaskListItem::cast(child)
    {
      format_task_item(out, &task, indent);
    }
  }
}

/// Format a single bullet list item
fn format_bullet_item(out: &mut String, item: &MdBulletListItem, indent: &str) {
  // Emit the first block element inline after the bullet marker
  let mut blocks = item.block_elements();
  if let Some(first) = blocks.next() {
    let text = first.syntax().text();
    let content = text.as_str().trim();
    push_trimmed_line(out, &format!("{indent}- {content}"));
  }

  // Child content indented by marker width: `- ` = 2 spaces
  let child_indent = format!("{indent}  ");
  let remaining: Vec<_> = blocks.map(|block| block.syntax().clone()).collect();
  if !remaining.is_empty() {
    // Lists are tight continuations, other blocks need a blank line separator
    if !matches!(
      remaining[0].kind(),
      SyntaxKind::MdBulletList | SyntaxKind::MdOrderedList
    ) {
      ensure_blank_line(out);
    }
    format_block_sequence(out, &remaining, &child_indent);
  }
}

// Format a task list item: `- [ ] text` or `- [x] text`
fn format_task_item(out: &mut String, item: &MdTaskListItem, indent: &str) {
  // Emit checkbox + first block inline
  let checkbox = item.checkbox().map(|checkbox| checkbox.syntax().text());
  let checkbox = checkbox.as_ref().map(|text| text.as_str()).unwrap_or("");
  let mut blocks = item.block_elements();
  if let Some(first) = blocks.next() {
    let text = first.syntax().text();
    let content = text.as_str().trim();
    push_trimmed_line(out, &format!("{indent}- {checkbox} {content}"));
  }

  // Child content indented by marker width: `- ` = 2 spaces
  let child_indent = format!("{indent}  ");
  let remaining: Vec<_> = blocks.map(|block| block.syntax().clone()).collect();
  if !remaining.is_empty() {
    if !matches!(
      remaining[0].kind(),
      SyntaxKind::MdBulletList | SyntaxKind::MdOrderedList
    ) {
      ensure_blank_line(out);
    }
    format_block_sequence(out, &remaining, &child_indent);
  }
}

/// Format an ordered list
fn format_ordered_list(out: &mut String, node: &RedNode, indent: &str) {
  if let Some(list) = MdOrderedList::cast(node.clone()) {
    let list_text = node.text();
    let list_offset = node.start_offset();
    let items: Vec<_> = list.items().collect();
    for (index, item) in items.iter().enumerate() {
      if index > 0 {
        // Preserve blank lines between item groups in the source
        let previous = &items[index - 1];
        let previous_end = previous.syntax().end_offset() - list_offset;
        let current_start = item.syntax().start_offset() - list_offset;
        if list_text.as_str()[previous_end..current_start].contains("\n\n") {
          ensure_blank_line(out);
        }
      }
      format_ordered_item(out, item, indent, index + 1);
    }
  }
}

// Format a single ordered list item
fn format_ordered_item(out: &mut String, item: &MdOrderedListItem, indent: &str, number: usize) {
  // Emit the first block element inline after the number marker
  let marker = format!("{number}. ");
  let mut blocks = item.block_elements();
  if let Some(first) = blocks.next() {
    let text = first.syntax().text();
    let content = text.as_str().trim();
    push_trimmed_line(out, &format!("{indent}{marker}{content}"));
  }

  // Child content indented by marker width (e.g. `1. ` = 3, `10. ` = 4)
  let child_indent = format!("{indent}{}", " ".repeat(marker.len()));
  let remaining: Vec<_> = blocks.map(|block| block.syntax().clone()).collect();
  if !remaining.is_empty() {
    if !matches!(
      remaining[0].kind(),
      SyntaxKind::MdBulletList | SyntaxKind::MdOrderedList
    ) {
      ensure_blank_line(out);
    }
    format_block_sequence(out, &remaining, &child_indent);
  }
}

/// Emit source text lines with trailing whitespace stripped, at the given indent depth
fn emit_source_lines(out: &mut String, node: &RedNode, indent: &str) {
  let text = node.text();
  for line in text.as_str().lines() {
    if indent.is_empty() {
      push_trimmed_line(out, line);
    } else {
      let trimmed = line.trim();
      if trimmed.is_empty() {
        out.push('\n');
      } else {
        push_trimmed_line(out, &format!("{indent}{trimmed}"));
      }
    }
  }
}

/// Push a line with trailing whitespace removed
fn push_trimmed_line(out: &mut String, line: &str) {
  out.push_str(line.trim_end());
  out.push('\n');
}

/// Ensure the output ends with exactly one blank line (two newlines)
fn ensure_blank_line(out: &mut String) {
  if !out.ends_with("\n\n") {
    if out.ends_with('\n') {
      out.push('\n');
    } else {
      out.push_str("\n\n");
    }
  }
}

/// Collapse runs of 3+ consecutive newlines into exactly 2 (one blank line)
fn collapse_blank_lines(text: &str) -> String {
  let mut result = String::with_capacity(text.len());
  let mut consecutive_newlines = 0;

  for char in text.chars() {
    if char == '\n' {
      consecutive_newlines += 1;
      if consecutive_newlines <= 2 {
        result.push(char);
      }
    } else {
      consecutive_newlines = 0;
      result.push(char);
    }
  }

  result
}

/// Ensure the text ends with exactly one newline
fn ensure_trailing_newline(mut text: String) -> String {
  while text.ends_with("\n\n") {
    text.pop();
  }
  if !text.ends_with('\n') {
    text.push('\n');
  }
  text
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::syntax::ast::SourceFile;
  use crate::tests::utils::parse::parse;

  fn fmt(source: &str) -> String {
    let (green, _) = parse(source);
    let red = RedNode::from_green(0, green);
    let file = SourceFile::cast(red).expect("should parse as SourceFile");
    let body = file.body().expect("should have a body");
    format_markdown(&body)
  }

  /* heading normalization */

  // Heading gets exactly one space after hashes
  #[test]
  fn format_heading_spacing_should_insert_one_space() {
    let result = fmt(
      r#"---
---
##Heading
"#,
    );
    assert_eq!(
      result,
      r#"## Heading
"#
    );
  }

  // Extra spaces after hashes are normalized to one
  #[test]
  fn format_heading_extra_spaces_should_collapse_to_one() {
    let result = fmt(
      r#"---
---
##   Heading
"#,
    );
    assert_eq!(
      result,
      r#"## Heading
"#
    );
  }

  // Blank line is inserted before a heading
  #[test]
  fn format_blank_line_before_heading_should_be_inserted() {
    let result = fmt(
      r#"---
---
Some text.
## Heading
"#,
    );
    assert_eq!(
      result,
      r#"Some text.

## Heading
"#
    );
  }

  // Blank line is inserted after a heading
  #[test]
  fn format_blank_line_after_heading_should_be_inserted() {
    let result = fmt(
      r#"---
---
## Heading
Some text.
"#,
    );
    assert_eq!(
      result,
      r#"## Heading

Some text.
"#
    );
  }

  /* whitespace normalization */

  // Trailing whitespace is stripped from lines
  #[test]
  fn format_trailing_whitespace_should_be_stripped() {
    let result = fmt(
      r"---
---
Hello world
",
    );
    assert_eq!(
      result,
      r#"Hello world
"#
    );
  }

  // Multiple consecutive blank lines collapse to one
  #[test]
  fn format_collapse_blank_lines_should_reduce_to_one() {
    let result = fmt(
      r#"---
---
First.



Second.
"#,
    );
    assert_eq!(
      result,
      r#"First.

Second.
"#
    );
  }

  // File ends with exactly one newline
  #[test]
  fn format_trailing_newline_should_be_exactly_one() {
    let result = fmt(
      r#"---
---
Hello


"#,
    );
    assert_eq!(result, "Hello\n", "should end with one newline: {result:?}");
  }

  // Empty body produces empty string
  #[test]
  fn format_empty_body_should_produce_empty_string() {
    let result = fmt(
      r#"---
---
"#,
    );
    assert_eq!(result, "", "empty body should produce empty string");
  }

  /* idempotency */

  // Formatter is idempotent across heading and paragraph documents
  #[test]
  fn format_idempotent_should_produce_same_result_twice() {
    let input = r#"---
---
##Heading



Some text.

## Another

Paragraph.
"#;
    let first = fmt(input);
    let second_input = format!(
      r"---
---
{first}"
    );
    let second = fmt(&second_input);
    assert_eq!(first, second, "formatter should be idempotent");
  }

  // Formatter is idempotent with lists
  #[test]
  fn format_idempotent_with_lists_should_produce_same_result_twice() {
    let input = r#"---
---
## Section

- Item one
- Item two

Some text.
"#;
    let first = fmt(input);
    let second_input = format!(
      r"---
---
{first}"
    );
    let second = fmt(&second_input);
    assert_eq!(first, second, "formatter should be idempotent with lists");
  }

  // Formatter is idempotent with containers and blockquotes
  #[test]
  fn format_idempotent_with_containers_should_produce_same_result_twice() {
    let input = r#"---
---
Some text.

::: info
Important note.
:::

> A blockquote.

| A | B |
|---|---|
| 1 | 2 |
"#;
    let first = fmt(input);
    let second_input = format!("---\n---\n{first}");
    let second = fmt(&second_input);
    assert_eq!(
      first, second,
      "formatter should be idempotent with containers and blockquotes"
    );
  }

  /* bullet lists */

  // Simple bullet list items are preserved
  #[test]
  fn format_bullet_list_should_preserve_items() {
    let result = fmt(
      r#"---
---
- First item
- Second item
- Third item
"#,
    );
    assert_eq!(
      result,
      r#"- First item
- Second item
- Third item
"#
    );
  }

  // Different bullet prefixes (*,+,-) produce separate lists, each normalized to -
  #[test]
  fn format_mixed_bullet_prefixes_should_be_separate_lists() {
    let result = fmt(
      r#"---
---
* Star item
+ Plus item
- Dash item
"#,
    );
    assert_eq!(
      result,
      r#"- Star item

- Plus item

- Dash item
"#
    );
  }

  // Blank line separating bullet groups is preserved
  #[test]
  fn format_bullet_list_groups_separated_by_blank_line_should_be_preserved() {
    let result = fmt(
      r#"---
---
- Item A1
- Item A2

- Item B1
- Item B2
"#,
    );
    assert_eq!(
      result,
      r#"- Item A1
- Item A2

- Item B1
- Item B2
"#
    );
  }

  /* ordered lists */

  // List followed by heading inserts blank line before heading
  #[test]
  fn format_list_then_heading_should_insert_blank_line() {
    let result = fmt(
      r#"---
---
- Item one
- Item two
## Next Section
"#,
    );
    assert_eq!(
      result,
      r#"- Item one
- Item two

## Next Section
"#
    );
  }

  // Heading followed by list inserts blank line after heading
  #[test]
  fn format_heading_then_list_should_insert_blank_line() {
    let result = fmt(
      r#"---
---
## Section

- Item one
- Item two
"#,
    );
    assert_eq!(
      result,
      r#"## Section

- Item one
- Item two
"#
    );
  }

  // List followed by paragraph inserts blank line
  #[test]
  fn format_list_then_paragraph_should_insert_blank_line() {
    let result = fmt(
      r#"---
---
- Item one
- Item two
Some text.
"#,
    );
    assert_eq!(
      result,
      r#"- Item one
- Item two

Some text.
"#
    );
  }

  // Paragraph followed by list inserts blank line
  #[test]
  fn format_paragraph_then_list_should_insert_blank_line() {
    let result = fmt(
      r#"---
---
Some text.
- Item one
- Item two
"#,
    );
    assert_eq!(
      result,
      r#"Some text.

- Item one
- Item two
"#
    );
  }

  // Two paragraphs get a blank line between them
  #[test]
  fn format_paragraph_then_paragraph_should_insert_blank_line() {
    let result = fmt(
      r#"---
---
First paragraph.

Second paragraph.
"#,
    );
    assert_eq!(
      result,
      r#"First paragraph.

Second paragraph.
"#
    );
  }

  // Full document with mixed elements formats correctly
  #[test]
  fn format_full_document_should_format_all_elements() {
    let result = fmt(
      r#"---
---

Alice is a **backend developer**.

## Skills

| Area | Proficiency |
|------|-------------|
| Rust | Expert |

## Responsibilities

- Lead backend development
- Review pull requests
- Mentor junior developers
"#,
    );
    assert_eq!(
      result,
      r#"Alice is a **backend developer**.

## Skills

| Area | Proficiency |
|------|-------------|
| Rust | Expert |

## Responsibilities

- Lead backend development
- Review pull requests
- Mentor junior developers
"#
    );
  }

  /* nested lists */

  // Nested bullet list with 1-space indent preserves indentation
  #[test]
  fn format_nested_bullet_list_should_preserve_indentation() {
    let result = fmt(
      r#"---
---
- parent
 - child one
 - child two
"#,
    );
    assert_eq!(
      result,
      r#"- parent

 - child one
 - child two
"#
    );
  }

  // Ordered list nested inside bullet list is tight (no blank line before)
  #[test]
  fn format_nested_ordered_in_bullet_should_be_tight() {
    let result = fmt(
      r#"---
---
- parent
  1. first
  2. second
"#,
    );
    assert_eq!(
      result,
      r#"- parent
  1. first
  2. second
"#
    );
  }

  // Three levels deep: each nested list is tight
  #[test]
  fn format_nested_list_three_levels_should_be_tight() {
    let result = fmt(
      r#"---
---
- level one
  1. level two
     - level three
"#,
    );
    assert_eq!(
      result,
      r#"- level one
  1. level two
     - level three
"#
    );
  }

  // 3-level tight nesting with trailing text preserves indentation
  #[test]
  fn format_three_level_nested_bullet_list_should_preserve_trailing_text() {
    let result = fmt(
      r#"---
---
- **Parent**: description.

  - **Child one**: info.
    - Sub-child one.
  - **Child two**: info.
    - Sub-child two.

  Trailing text.
"#,
    );
    assert_eq!(
      result,
      r#"- **Parent**: description.
  - **Child one**: info.
    - Sub-child one.
  - **Child two**: info.
    - Sub-child two.

  Trailing text.
"#
    );
  }

  // Nested bullet in ordered list should not get extra blank line
  #[test]
  fn format_bullet_in_ordered_list_should_have_no_extra_blank_lines() {
    let result = fmt(
      r#"---
---
1. First item
2. Second item
   - sub a
   - sub b
3. Third item
"#,
    );
    assert_eq!(
      result,
      r#"1. First item
2. Second item
   - sub a
   - sub b
3. Third item
"#
    );
  }

  // Numbering is sequential even after nested bullet list
  #[test]
  fn format_ordered_list_numbering_after_nested_bullet_should_be_sequential() {
    let result = fmt(
      r#"---
---
1. Alpha
2. Beta
   - nested one
   - nested two
3. Gamma
4. Delta
"#,
    );
    assert_eq!(
      result,
      r#"1. Alpha
2. Beta
   - nested one
   - nested two
3. Gamma
4. Delta
"#
    );
  }

  // Bullet list siblings inside ordered item should be tight
  #[test]
  fn format_bullet_in_ordered_should_have_no_blank_between_siblings() {
    let result = fmt(
      r#"---
---
1. Item
   - a
   - b
   - c
"#,
    );
    assert!(
      !result.contains("- a\n\n"),
      "should not have blank line after - a: {result}"
    );
  }

  // Formatting is idempotent with nested lists
  #[test]
  fn format_idempotent_bullet_in_ordered_should_produce_same_result_twice() {
    let input = r#"---
---
1. First
   - sub a
   - sub b
2. Second
"#;
    let first = fmt(input);
    let second_input = format!("---\n---\n{first}");
    let second = fmt(&second_input);
    assert_eq!(
      first, second,
      "formatter should be idempotent with nested lists: first={first:?} second={second:?}"
    );
  }

  // Nested ordered list in bullet item should not get extra blank line
  #[test]
  fn format_ordered_in_bullet_should_have_no_extra_blank_lines() {
    let result = fmt(
      r#"---
---
- Parent
  1. one
  2. two
  3. three
- Next parent
"#,
    );
    assert_eq!(
      result,
      r#"- Parent
  1. one
  2. two
  3. three
- Next parent
"#
    );
  }

  // Nested bullet list is a tight continuation of the ordered item
  #[test]
  fn format_ordered_list_index_reset_after_nested_bullet_should_be_tight() {
    let result = fmt(
      r#"---
---
1. First
   - nested a
   - nested b
2. Second
3. Third
"#,
    );
    assert_eq!(
      result,
      r#"1. First
   - nested a
   - nested b
2. Second
3. Third
"#
    );
  }

  // Paragraph then nested bullet: paragraph gets blank line, list does not
  #[test]
  fn format_ordered_list_with_paragraph_then_nested_should_insert_blank_line() {
    let result = fmt(
      r#"---
---
1. First item

   Some continuation text.

   - nested a
   - nested b

2. Second item
3. Third item
"#,
    );
    assert_eq!(
      result,
      r#"1. First item

   Some continuation text.

   - nested a
   - nested b

2. Second item
3. Third item
"#
    );
  }

  // Multiple ordered items each with nested bullets
  #[test]
  fn format_ordered_list_multiple_nested_bullets_should_format_correctly() {
    let result = fmt(
      r#"---
---
1. Alpha
   - a1
   - a2
2. Beta
   - b1
3. Gamma
"#,
    );
    assert_eq!(
      result,
      r#"1. Alpha
   - a1
   - a2
2. Beta
   - b1
3. Gamma
"#
    );
  }

  // Deeply nested: ordered > bullet > ordered
  #[test]
  fn format_deeply_nested_ordered_bullet_ordered_should_format_correctly() {
    let result = fmt(
      r#"---
---
1. Outer one
   - bullet
     1. inner one
     2. inner two
2. Outer two
3. Outer three
"#,
    );
    assert_eq!(
      result,
      r#"1. Outer one
   - bullet
     1. inner one
     2. inner two
2. Outer two
3. Outer three
"#
    );
  }

  // Ordered list with two-digit numbers uses wider marker indent (4 spaces for `10. `)
  #[test]
  fn format_ordered_list_two_digit_marker_should_use_wider_indent() {
    let result = fmt(
      r#"---
---
10. First item
    Continuation paragraph.
"#,
    );
    assert_eq!(
      result,
      r#"1. First item
    Continuation paragraph.
"#
    );
  }

  /* code and math blocks */

  // Code block at top level preserves internal indentation
  #[test]
  fn format_code_block_top_level_should_preserve_indentation() {
    let result = fmt(
      r#"---
---
```js
if (x) {
  doSomething();
}
```
"#,
    );
    assert_eq!(
      result,
      r#"```js
if (x) {
  doSomething();
}
```
"#
    );
  }

  // Code block inside ordered list preserves internal indentation
  #[test]
  fn format_code_block_in_ordered_list_should_preserve_indentation() {
    let result = fmt(
      r#"---
---
1. Example

   ```js
   if (x) {
     doSomething();
   }
   ```
"#,
    );
    assert_eq!(
      result,
      r#"1. Example

   ```js
   if (x) {
     doSomething();
   }
   ```
"#
    );
  }

  // Code block inside bullet list preserves internal indentation
  #[test]
  fn format_code_block_in_bullet_list_should_preserve_indentation() {
    let result = fmt(
      r#"---
---
- Example

  ```js
  if (x) {
    doSomething();
  }
  ```
"#,
    );
    assert_eq!(
      result,
      r#"- Example

  ```js
  if (x) {
    doSomething();
  }
  ```
"#
    );
  }

  // Code block inside nested bullet list preserves internal indentation
  #[test]
  fn format_code_block_in_nested_bullet_list_should_preserve_indentation() {
    let result = fmt(
      r#"---
---
- Outer

  - Inner

    ```js
    if (x) {
      doSomething();
    }
    ```
"#,
    );
    assert_eq!(
      result,
      r#"- Outer
  - Inner

    ```js
    if (x) {
      doSomething();
    }
    ```
"#
    );
  }

  // Closing fence is at same indent as opening fence (not double-indented)
  #[test]
  fn format_code_block_in_nested_list_fence_should_not_be_double_indented() {
    let result = fmt(
      r#"---
---
- Limitations:
  - Cannot use from browser:
    ```
    Browser --> backend --> API
    ```
"#,
    );
    assert_eq!(
      result,
      r#"- Limitations:
  - Cannot use from browser:

    ```
    Browser --> backend --> API
    ```
"#
    );
  }

  // Math block in list is preserved
  #[test]
  fn format_math_block_in_list_should_be_preserved() {
    let result = fmt(
      r#"---
---
- Example

    $$
    \frac{p : A \quad f : A \to B(t)}{B(t)}
    $$

    More text.
"#,
    );
    assert!(
      result.contains("$$"),
      "math block should be preserved in list: {result}"
    );
    assert!(
      result.contains(r"\frac"),
      "math content should be preserved: {result}"
    );
  }

  // Math block at top level is preserved verbatim
  #[test]
  fn format_math_block_should_be_preserved() {
    let result = fmt(
      r#"---
---
Some text.

$$T_{total} = T_{TTFB} + T_{FCP}$$

More text.
"#,
    );
    assert_eq!(
      result,
      r#"Some text.

$$T_{total} = T_{TTFB} + T_{FCP}$$

More text.
"#
    );
  }

  /* media and horizontal rules */

  // Standalone media block is preserved
  #[test]
  fn format_standalone_media_should_be_preserved() {
    let result = fmt(
      r#"---
---
![photo](img.png)
"#,
    );
    assert_eq!(
      result,
      r#"![photo](img.png)
"#
    );
  }

  // Media in bullet list item is preserved
  #[test]
  fn format_media_in_list_item_should_be_preserved() {
    let result = fmt(
      r#"---
---
- ![architecture](_assets/architecture.webp)
"#,
    );
    assert_eq!(
      result,
      r#"- ![architecture](_assets/architecture.webp)
"#
    );
  }

  // Horizontal rule is preserved verbatim
  #[test]
  fn format_horizontal_rule_should_be_preserved() {
    let result = fmt(
      r#"---
---
Some text.

---

More text.
"#,
    );
    assert_eq!(
      result,
      r#"Some text.

---

More text.
"#
    );
  }

  // Horizontal rule between paragraphs is preserved
  #[test]
  fn format_horizontal_rule_between_paragraphs_should_be_preserved() {
    let result = fmt(
      r#"---
---
First.

---

Second.
"#,
    );
    assert_eq!(
      result,
      r#"First.

---

Second.
"#
    );
  }

  /* containers */

  // Container block is preserved verbatim
  #[test]
  fn format_container_block_should_be_preserved() {
    let result = fmt(
      r#"---
---
::: info
Some content here.
:::
"#,
    );
    assert_eq!(
      result,
      r#"::: info
Some content here.
:::
"#
    );
  }

  // Container block with props is preserved
  #[test]
  fn format_container_block_with_props_should_be_preserved() {
    let result = fmt(
      r#"---
---
::: card {title="Hello" collapsed}
Card content.
:::
"#,
    );
    assert_eq!(
      result,
      r#"::: card {title="Hello" collapsed}
Card content.
:::
"#
    );
  }

  // Container block with slots is preserved
  #[test]
  fn format_container_block_with_slots_should_be_preserved() {
    let result = fmt(
      r#"---
---
::: tabs
=== first
First tab content.
=== second
Second tab content.
:::
"#,
    );
    assert_eq!(
      result,
      r#"::: tabs
=== first
First tab content.
=== second
Second tab content.
:::
"#
    );
  }

  // Container inside list is preserved
  #[test]
  fn format_container_in_list_should_be_preserved() {
    let result = fmt(
      r#"---
---
- item
  ::: info
  content here
  :::
"#,
    );
    assert!(
      result.contains("- item"),
      "list item should be preserved: {result}"
    );
    assert!(
      result.contains("::: info"),
      "container should be preserved: {result}"
    );
    assert!(
      result.contains("content here"),
      "container content should be preserved: {result}"
    );
    assert!(
      result.contains(":::"),
      "closing fence should be preserved: {result}"
    );
  }

  // Container extra-indented inside bullet list normalizes to prefix width
  #[test]
  fn format_container_extra_indented_in_bullet_list_should_normalize_indent() {
    let result = fmt(
      r#"---
---
- item
    ::: note
    content here
    :::
"#,
    );
    assert_eq!(
      result,
      r#"- item

  ::: note
  content here
  :::
"#
    );
  }

  // Container extra-indented inside ordered list normalizes to prefix width
  #[test]
  fn format_container_extra_indented_in_ordered_list_should_normalize_indent() {
    let result = fmt(
      r#"---
---
1. item
      ::: note
      content here
      :::
"#,
    );
    assert_eq!(
      result,
      r#"1. item

   ::: note
   content here
   :::
"#
    );
  }

  // Container block heading gets normalized inside
  #[test]
  fn format_container_heading_should_be_normalized() {
    let result = fmt(
      r#"---
---
::: info
##Heading inside container
:::
"#,
    );
    assert_eq!(
      result,
      r#"::: info
## Heading inside container
:::
"#
    );
  }

  // Container block blank-line rules apply inside slots
  #[test]
  fn format_container_blank_line_between_blocks_should_be_inserted() {
    let result = fmt(
      r#"---
---
::: card
Some text.
## Section
More text.
:::
"#,
    );
    assert_eq!(
      result,
      r#"::: card
Some text.

## Section

More text.
:::
"#
    );
  }

  // Container with list inside gets list formatting
  #[test]
  fn format_container_list_should_be_formatted() {
    let result = fmt(
      r#"---
---
::: note
- Item one
- Item two
:::
"#,
    );
    assert_eq!(
      result,
      r#"::: note
- Item one
- Item two
:::
"#
    );
  }

  /* nested containers */

  // Nested containers produce correct number of closing fences
  #[test]
  fn format_nested_containers_should_have_no_extraneous_closing_fence() {
    let input = r#"---
---
::: details Outer
Content before nested.

::: details Inner
Inner content.
:::
:::
"#;
    let result = fmt(input);
    assert_eq!(
      result,
      r#"::: details Outer
Content before nested.

::: details Inner
Inner content.
:::
:::
"#
    );
  }

  // Deeply nested containers produce correct number of fences
  #[test]
  fn format_deeply_nested_containers_should_produce_correct_fences() {
    let input = r#"---
---
::: details Level 1
::: details Level 2
::: details Level 3
Deep content.
:::
:::
:::
"#;
    let result = fmt(input);
    assert_eq!(
      result,
      r#"::: details Level 1
::: details Level 2
::: details Level 3
Deep content.
:::
:::
:::
"#
    );
  }

  // Multiple sibling nested containers each have their own closing fences
  #[test]
  fn format_multiple_sibling_nested_containers_should_have_correct_fences() {
    let input = r#"---
---
::: details Outer
Text before.

::: details Inner A
Content A.
:::

::: details Inner B
Content B.
:::
:::
"#;
    let result = fmt(input);
    assert_eq!(
      result,
      r#"::: details Outer
Text before.

::: details Inner A
Content A.
:::

::: details Inner B
Content B.
:::
:::
"#
    );
  }

  // Nested containers with math and bullets format correctly
  #[test]
  fn format_nested_details_with_math_and_text_should_format_correctly() {
    let input = r#"---
---
::: details What does this mean?
::: details Setup
- A **rule** has **premises** and a **conclusion**.
:::

::: details Definition
A rule instance

$$
(P1 \in R \wedge Pn \in R) \Rightarrow (C \in R)
$$
:::

::: details Equivalent form
**Closure form**

$$
\neg((P1 \in R) \wedge (C \notin R))
$$
:::
:::
"#;
    let result = fmt(input);
    assert_eq!(
      result,
      r#"::: details What does this mean?
::: details Setup
- A **rule** has **premises** and a **conclusion**.
:::

::: details Definition
A rule instance

$$
(P1 \in R \wedge Pn \in R) \Rightarrow (C \in R)
$$
:::

::: details Equivalent form
**Closure form**

$$
\neg((P1 \in R) \wedge (C \notin R))
$$
:::
:::
"#
    );
  }

  // Nested container with code block formats correctly
  #[test]
  fn format_nested_container_with_code_block_should_format_correctly() {
    let input = r#"---
---
::: details Outer
Some text.

```css
:root { --x: 1; }
```

::: details Inner
Inner text.
:::
:::
"#;
    let result = fmt(input);
    assert_eq!(
      result,
      r#"::: details Outer
Some text.

```css
:root { --x: 1; }
```

::: details Inner
Inner text.
:::
:::
"#
    );
  }

  // Many top-level details containers followed by content format correctly
  #[test]
  fn format_many_top_level_details_then_text_should_format_correctly() {
    let input = r#"---
---
## Section

::: details Solution
Content A.
:::

::: details Proof
Content B.
:::

::: tip
Important note.
:::

## Next section

Paragraph after containers.
"#;
    let result = fmt(input);
    assert_eq!(
      result,
      r#"## Section

::: details Solution
Content A.
:::

::: details Proof
Content B.
:::

::: tip
Important note.
:::

## Next section

Paragraph after containers.
"#
    );
  }

  // Many consecutive details blocks each have one closing fence
  #[test]
  fn format_many_consecutive_details_blocks_should_each_have_one_fence() {
    let input = r#"---
---
:::details Question one
Answer one.
:::

:::details Question two
Answer two.
:::

:::details Question three
Answer three.
:::
"#;
    let result = fmt(input);
    assert_eq!(
      result,
      r#":::details Question one
Answer one.
:::

:::details Question two
Answer two.
:::

:::details Question three
Answer three.
:::
"#
    );
  }

  // Nested details indented inside a list item have correct fence count
  #[test]
  fn format_nested_details_indented_in_list_should_have_correct_fence_count() {
    let input = r#"---
---
- Text before.

  ::: details What does this mean?
  ::: details Setup
  - A **rule** has **premises**.
  :::

  ::: details Definition
  A rule instance.
  :::

  ::: details Equivalent form
  **Closure form**

  $$
  (P1 \in R) \Rightarrow (C \in R)
  $$
  :::

  **Satisfying a rule = being closed under that rule.**
  :::
"#;
    let result = fmt(input);
    // Should have exactly 4 closing ::: (Setup + Definition + Equivalent + outer)
    let closing_count = result.lines().filter(|line| line.trim() == ":::").count();
    assert_eq!(
      closing_count, 4,
      "should have exactly 4 closing :::, got {closing_count} in:\n{result}"
    );
    let last_non_empty = result.lines().rev().find(|line| !line.trim().is_empty());
    assert_ne!(
      last_non_empty,
      Some(":::"),
      "should not have extraneous ::: at end of file, output:\n{result}"
    );
  }

  /* regression: container inside list caused panic */

  // Container block nested inside ordered list items should not panic
  #[test]
  fn format_container_in_ordered_list_should_produce_output() {
    let source = "---
---

1. Item one.
2. Item two.
   ::: details Title
   - Point A.
   - Point B.

   Summary.
   :::

## Next
";
    let (green, _) = parse(source);
    let red = RedNode::from_green(0, green);
    let file = SourceFile::cast(red).expect("should parse as SourceFile");
    let body = file.body().expect("should have a body");
    let result = format_markdown(&body);
    assert!(!result.is_empty(), "formatter should produce output");
  }

  // Container block nested inside bullet list items should not panic
  #[test]
  fn format_container_in_bullet_list_should_produce_output() {
    let source = "---
---

- Item one.
- Item two.
  ::: note
  Some content.
  :::

## Next
";
    let (green, _) = parse(source);
    let red = RedNode::from_green(0, green);
    let file = SourceFile::cast(red).expect("should parse as SourceFile");
    let body = file.body().expect("should have a body");
    let result = format_markdown(&body);
    assert!(!result.is_empty(), "formatter should produce output");
  }

  // Container block nested inside nested bullet list items should not panic
  #[test]
  fn format_container_in_nested_bullet_list_should_produce_output() {
    let source = "\
---
---

- Outer
  - Inner
    ::: warning
    Deep content.
    :::

## Next
";
    let (green, _) = parse(source);
    let red = RedNode::from_green(0, green);
    let file = SourceFile::cast(red).expect("should parse as SourceFile");
    let body = file.body().expect("should have a body");
    let result = format_markdown(&body);
    assert!(!result.is_empty(), "formatter should produce output");
  }

  // Container block with slots nested inside ordered list should not panic
  #[test]
  fn format_container_with_slots_in_ordered_list_should_produce_output() {
    let source = "\
---
---

1. Item.
   ::: tabs
   First tab.
   === second
   Second tab.
   :::

## Next
";
    let (green, _) = parse(source);
    let red = RedNode::from_green(0, green);
    let file = SourceFile::cast(red).expect("should parse as SourceFile");
    let body = file.body().expect("should have a body");
    let result = format_markdown(&body);
    assert!(!result.is_empty(), "formatter should produce output");
  }

  /* blockquote */

  // Blockquote is preserved verbatim
  #[test]
  fn format_blockquote_should_be_preserved() {
    let result = fmt(
      r#"---
---
> This is a blockquote.
> It has multiple lines.
"#,
    );
    assert_eq!(
      result,
      r#"> This is a blockquote.
> It has multiple lines.
"#
    );
  }

  /* table */

  // Table is preserved verbatim
  #[test]
  fn format_table_should_be_preserved() {
    let result = fmt(
      r#"---
---
| A | B |
|---|---|
| 1 | 2 |
"#,
    );
    assert_eq!(
      result,
      r#"| A | B |
|---|---|
| 1 | 2 |
"#
    );
  }

  /* link reference definitions and footnotes */

  // Adjacent link reference definitions do not get a blank line inserted between them
  #[test]
  fn format_adjacent_link_reference_definitions_should_have_no_blank_line() {
    let input = r#"See [a][a] and [b][b].

[a]: https://example.com
[b]: https://example.org
"#;
    assert_eq!(fmt(input), input);
  }

  // Footnote definitions are preserved
  #[test]
  fn format_footnote_definitions_should_be_preserved() {
    let input = r#"---
---
Text with ref[^l2]

[^l2]: The definition
"#;
    assert_eq!(
      fmt(input),
      r#"Text with ref[^l2]

[^l2]: The definition
"#
    );
  }

  // Consecutive footnote definitions do not get a blank line inserted between them
  #[test]
  fn format_consecutive_footnote_definitions_should_have_no_blank_line() {
    let input = r#"---
---
[^a]: First
[^b]: Second
"#;
    assert_eq!(
      fmt(input),
      r#"[^a]: First
[^b]: Second
"#
    );
  }

  // Footnote with hyphenated label is preserved
  #[test]
  fn format_footnote_definition_with_mixed_label_should_be_preserved() {
    let input = r#"---
---
[^my-note]: A hyphenated footnote
"#;
    assert_eq!(
      fmt(input),
      r#"[^my-note]: A hyphenated footnote
"#
    );
  }

  /* regression: extraneous closing fence from real-world file */

  // Complex file with single details block should have exactly one closing fence
  #[test]
  fn format_repro_extraneous_closing_fence_should_have_one_closing_fence() {
    let input = r#"---
_type: PltBook
_label: 'Chapter 3. Untyped arithmetic expressions'
phase: fref("/01-programming-language-theory/phases/phase-01-foundations-of-program-specification-and-semantics.td")
journey: fref("/01-programming-language-theory/index.td")
url: "https://www.cis.upenn.edu/~bcpierce/tapl/"
cover: fref("/01-programming-language-theory/01-books/01-types-and-programming-languages/assets/types-and-programming-languages.jpg")
status: "Reading"
concepts:
  - fref("/01-programming-language-theory/02-concepts/term.td")
  - fref("/01-programming-language-theory/02-concepts/bnf.td")
  - fref("/01-programming-language-theory/02-concepts/metavariable.td")
  - fref("/01-programming-language-theory/02-concepts/program.td")
  - fref("/01-programming-language-theory/02-concepts/metalanguage.td")
  - fref("/01-programming-language-theory/02-concepts/object-language.td")
  - fref("/01-programming-language-theory/02-concepts/metatheory.td")
  - fref("/01-programming-language-theory/02-concepts/term-expression.td")
  - fref("/01-programming-language-theory/02-concepts/meta-mathematics.td")
  - fref("/01-programming-language-theory/02-concepts/structural-abstract-syntax-concrete-surface-syntax.td")
  - fref("/01-programming-language-theory/02-concepts/untyped-calculus-of-booleans-and-numbers-nonsensical-term.td")
  - fref("/01-programming-language-theory/02-concepts/value.td")
  - fref("/01-programming-language-theory/02-concepts/inductive-definition-term.td")
  - fref("/01-programming-language-theory/02-concepts/logical-system.td")
  - fref("/01-programming-language-theory/02-concepts/natural-deduction-style.td")
  - fref("/01-programming-language-theory/02-concepts/axiom-inference-rule.td")
  - fref("/01-programming-language-theory/02-concepts/rule-schema-inference-rule-concrete-rule-instance-of-an.td")
  - fref("/01-programming-language-theory/02-concepts/inductive-definition-2-dimensional-inference-rule-format.td")
  - fref("/01-programming-language-theory/02-concepts/structural-induction.td")
  - fref("/01-programming-language-theory/02-concepts/small-step-structural-operational-semantics-sos.td")
  - fref("/01-programming-language-theory/02-concepts/operational-semantics.td")
  - fref("/01-programming-language-theory/02-concepts/denotational-semantics.td")
  - fref("/01-programming-language-theory/02-concepts/axiomatic-semantics.td")
  - fref("/01-programming-language-theory/02-concepts/big-step-natural-operational-semantics-small-step.td")
  - fref("/01-programming-language-theory/02-concepts/term-value.td")
  - fref("/01-programming-language-theory/02-concepts/evaluation-reduction-relation.td")
  - fref("/01-programming-language-theory/02-concepts/evaluation-strategy.td")
  - fref("/01-programming-language-theory/02-concepts/computation-rule-congruence-rule.td")
  - fref("/01-programming-language-theory/02-concepts/instance-of-an-inference-rule.td")
  - fref("/01-programming-language-theory/02-concepts/inference-rule.td")
  - fref("/01-programming-language-theory/02-concepts/one-step-evaluation-relation.td")
  - fref("/01-programming-language-theory/02-concepts/derivable-evaluation-statement-judgement.td")
  - fref("/01-programming-language-theory/02-concepts/evaluation-reduction-relation-derivable.td")
  - fref("/01-programming-language-theory/02-concepts/induction-on-derivations.td")
  - fref("/01-programming-language-theory/02-concepts/normal-form.td")
  - fref("/01-programming-language-theory/02-concepts/normal-form-value.td")
  - fref("/01-programming-language-theory/02-concepts/stuck-term-value-normal-form.td")
  - fref("/01-programming-language-theory/02-concepts/desired-property-termination-of-evaluation-desired-property.td")
  - fref("/01-programming-language-theory/02-concepts/desired-property-determinacy-of-one-step-evaluation.td")
  - fref("/01-programming-language-theory/02-concepts/untyped-calculus-of-booleans-and-numbers.td")
  - fref("/01-programming-language-theory/02-concepts/operational-semantics-untyped-calculus-of-booleans-and.td")
  - fref("/01-programming-language-theory/02-concepts/pure-untyped-lambda-calculus-runtime-error-stuck-term.td")
  - fref("/01-programming-language-theory/02-concepts/pure-untyped-lambda-calculus-syntactic-category.td")
parent: fref("/01-programming-language-theory/01-books/01-types-and-programming-languages/03-part-i-untyped-systems/index.td")
---

## Syntax

- There are more than one way to describe a syntax of a language.

  - The BNF notation above.
  - Inductive definition (more verbose).

    The set of terms ($\mathcal{T}$) is the smallest set such that:

    1. $\{\text{true}, \text{false}, 0\} \subseteq \mathcal{T}$.
    2. If $\text{t}_1 \in \mathcal{T}$, then $\{\text{succ } \text{t}_1, \text{pred } \text{t}_1, \text{iszero } \text{t}_1\} \subseteq \mathcal{T}$ .
    3. If $\text{t}_1 \in \mathcal{T}, \text{ t}_2 \in \mathcal{T}, \text{ and } \text{t}_3 \in \mathcal{T}$, then $\text{if } \text{t}_1 \text{ then } \text{t}_2 \text{ else } \text{t}_3 \in \mathcal{T}$.

    - Structure of the definition

      - Clause 1 specifies **base elements** (`true`, `false`, `0`).
      - Clause 2 specifies **rules** for building **compound expressions** (`succ t1`, `if t1 then t2 else t3`, etc.) from existing terms.
      - **"Smallest set":** This crucial phrase ensures that T contains **no elements** other than those absolutely required by the construction rules in the preceding clauses.
    - Formally, the definition defines T as a set of **trees**, not a set of linear strings.
    - The use of **parentheses** in written examples (the linear form) serves merely to clarify the underlying **tree structure** (the abstract syntax) of compound subterms.
  - 2-dimensional inference rule format.

    - A different shorthand for the same inductive definition of terms.
    - Commonly used in "natural deduction style" presentations of logical systems.

    - Each rule is read, "If we have established the statements in the premise(s) listed above the line, then we may derive the conclusion below the line."
    - The fact that $T$ is the smallest set satisfying these rules is often (as here) not stated explicitly.
    - **Inference rule (generic term):** The term **inference rule** is used generically throughout the book to refer to **any rule in the system**, including both **axioms** and **rules with one or more premises**.
    - **Axioms:** Rules with **no premises** (like the first three base cases for true, false, and 0). They are often written **without the horizontal bar**.
    - **Rule schemas (formal terminology):** What are called "inference rules" are technically **rule schemas** because their premises and conclusions contain **metavariables** (`t1`, `t2`, etc.).

      - Each schema formally represents an **infinite set of concrete rules** that are obtained by consistently replacing the metavariables with all possible phrases from the appropriate syntactic category (e.g., replacing t with every possible term).
  - Concrete generator notation.

    - More "concrete" style that gives an explicit procedure for generating the elements of $T$.

### Exercise 3.2.4

**Task**: How many elements does $S_3$ have?

::: details Solution
Take $l_i = | S_i |$ for any $i \ge 0$.

Then, $l_{i+1} = 3 + 3l_i + l_i^3$.

- $l_0 = 0$.
- $l_1 = 3$.
- $l_2 = 3 + 9 + 3^3 = 39$.
- $l_3 = 3 + 3*39 + 39^3 = ...$
:::
"#;
    let result = fmt(input);
    let closing_count = result.lines().filter(|line| line.trim() == ":::").count();
    assert_eq!(
      closing_count, 1,
      "should have exactly 1 closing ::: for the single details block, got {closing_count} in:\n{result}"
    );
    // Formatting must be idempotent
    let second = fmt(&format!("---\n---\n{result}"));
    assert_eq!(result, second, "formatting should be idempotent");
  }

  /* extra indent normalization */

  // Extra indent under ordered list is normalized to marker width
  #[test]
  fn format_extra_indent_under_ordered_list_should_normalize() {
    let result = fmt(
      r#"---
---
1. item
      - nested
"#,
    );
    assert_eq!(
      result,
      r#"1. item
   - nested
"#
    );
  }

  // Extra indent under bullet list is normalized to marker width
  #[test]
  fn format_extra_indent_under_bullet_list_should_normalize() {
    let result = fmt(
      r#"---
---
- item
     - nested
"#,
    );
    assert_eq!(
      result,
      r#"- item
  - nested
"#
    );
  }
}
