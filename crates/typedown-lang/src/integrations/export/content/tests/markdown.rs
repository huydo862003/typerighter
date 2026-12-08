use super::super::export_page_resource_markdown;
use crate::tests::utils::fixture::{load_vault_fixture, load_vault_fixture_at};

#[test]
fn export_should_content_body() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_with_content.td");
  let result = export_page_resource_markdown(&db, project, file);
  let exported = result.expect("should export");
  assert!(
    exported.content.contains("Hello world"),
    "content should contain body text: {}",
    exported.content
  );
}

#[test]
fn export_should_markdown_body() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_with_content.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  assert_eq!(
    exported.content,
    r"Hello world
"
  );
}

#[test]
fn export_should_all_markdown_elements() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(content.contains("# Heading 1"), "should contain h1");
  assert!(content.contains("## Heading 2"), "should contain h2");
  assert!(content.contains("**bold**"), "should contain bold");
  assert!(content.contains("- bullet one"), "should contain bullet");
  assert!(content.contains("[link text]"), "should contain link");
  assert!(
    content.contains("```js{1,3}"),
    "should preserve code block range indicator: {content}",
  );
}

#[test]
fn export_should_container_shorthand() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_container_shorthand.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains(
      r"::: toc
:::
"
    ),
    "should expand [[[toc]]] to empty container: {content}",
  );
  assert!(
    content.contains(
      r"::: grid {cols=2}
:::
"
    ),
    "should expand [[[grid {{cols=2}}]]] to container with props: {content}",
  );
  assert!(
    content.contains(
      r"::: directory-index
:::
"
    ),
    "should expand [[[directory-index]]] with kebab-case: {content}",
  );
}

#[test]
fn export_should_unresolved_interpolation_as_empty() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_unresolved_interp.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    !content.contains("question"),
    "unresolved interpolation should not appear in output: {content}",
  );
  assert!(
    content.contains(
      r"::: info
"
    ),
    "container should still be present: {content}",
  );
}

#[test]
fn export_should_nested_blocks_without_extra_indentation() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_nested_blocks.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  let content = &exported.content;

  for line in content.lines() {
    let indent = line.len() - line.trim_start().len();
    assert!(
      indent < 4 || line.trim_start().is_empty(),
      r"line has {indent} spaces of indentation (would become code block): '{line}'
full content:
{content}",
    );
  }

  assert!(
    content.contains(
      r"nested paragraph
"
    ),
    "nested paragraph should not have leading whitespace: {content}",
  );
  assert!(
    content.contains(
      r"> blockquote content
"
    ),
    "blockquote should use > prefix: {content}",
  );
  assert!(
    content.contains(
      r"- item one
"
    ),
    "list item should use - marker: {content}",
  );
}

#[test]
fn export_should_container_with_title() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  assert!(
    exported.content.contains("::: details Click to expand"),
    "should contain container with title: {}",
    exported.content,
  );
}

#[test]
fn export_should_fref_uses_base_path() {
  let (db, project, file) = load_vault_fixture_at(
    "src/integrations/export/content/tests/fixtures/base_path_vault",
    "with_fref.td",
  );
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  assert!(
    exported.content.contains("[Alice](/blog/alice)"),
    "fref should use base_path /blog: {}",
    exported.content
  );
}

#[test]
fn export_should_fref_resolves_image_asset_to_markdown_image() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "with_asset_fref.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  assert!(
    exported.content.contains("![icon](/icon.svg)"),
    "image asset fref should produce markdown image: {}",
    exported.content
  );
}

#[test]
fn export_should_fref_default_base_path() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "with_fref.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  assert!(
    !exported.content.contains("/blog"),
    "default base_path should not have /blog prefix: {}",
    exported.content
  );
}

#[test]
fn export_should_separates_blocks_with_blank_lines() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_with_content.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  let lines: Vec<&str> = exported.content.lines().collect();
  let heading_indices: Vec<usize> = lines
    .iter()
    .enumerate()
    .filter(|(_, line)| line.starts_with('#'))
    .map(|(index, _)| index)
    .collect();
  for &index in &heading_indices {
    if index > 0 {
      assert_eq!(
        lines[index - 1],
        "",
        r"heading at line {index} should be preceded by blank line:
{}",
        exported.content
      );
    }
  }
}

#[test]
fn export_should_markdown_paragraph_continuation_joins_with_space() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "paragraph_continuation.td");
  let exported = export_page_resource_markdown(&db, project, file).expect("should export");
  let content = &exported.content;

  // Continuation line should be joined with a single space
  assert!(
    content.contains("paragraph that continues on the next line"),
    "continuation lines should join with a space: {content}"
  );

  // Bold + dash should stay as a single paragraph
  assert!(
    content.contains("**bold title** - with a dash"),
    "bold + dash should remain inline: {content}"
  );

  // Indented continuation should also join with a single space
  assert!(
    content.contains("Paragraph with indented continuation and another line."),
    "indented continuation should join with a space: {content}"
  );

  // No-indent continuation
  assert!(
    content.contains("No indent at all on this continuation line either."),
    "no-indent continuation should join with a space: {content}"
  );

  // Deep indent continuation
  assert!(
    content.contains("Deep indent here with six spaces on the next line."),
    "deep-indent continuation should collapse to one space: {content}"
  );

  // Inline code spaces must be preserved across continuation
  assert!(
    content.contains("`foo   bar`"),
    "inline code spaces must not be collapsed: {content}"
  );
  assert!(
    content.contains("`foo   bar` must preserve spaces across continuation."),
    "continuation after inline code should join with a space: {content}"
  );
}

#[test]
fn export_should_markdown_body_only_file() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "body_only.td");
  let exported =
    export_page_resource_markdown(&db, project, file).expect("body-only file should export");
  assert!(
    exported
      .content
      .contains("This file has no frontmatter at all.")
  );
  assert!(exported.schema.is_none());
}
