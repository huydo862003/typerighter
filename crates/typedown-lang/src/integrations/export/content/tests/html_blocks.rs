use super::super::export_page_resource_html;
use crate::tests::utils::fixture::load_vault_fixture;

#[test]
fn export_html_should_simple_paragraph() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_with_content.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert_eq!(
    exported.content,
    r"<p>Hello world</p>
"
  );
}

#[test]
fn export_html_should_headings() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  // leading H1 is stripped from content - layout renders the title
  assert!(
    !exported.content.contains("<h1"),
    "h1 should be stripped from content: {}",
    exported.content
  );
  assert!(exported.content.contains(
    r##"<h2 id="heading-2">Heading 2&nbsp;<a class="td-header-anchor" href="#heading-2""##
  ));
  // H1 is not a TOC entry; only H2+ headings appear in headings
  assert_eq!(exported.headings.len(), 1);
  assert_eq!(exported.headings[0].level, 2);
  assert_eq!(exported.headings[0].slug, "heading-2");
  assert_eq!(exported.title.as_deref(), Some("Heading 1"));
}

#[test]
fn export_html_should_heading_titles_preserve_special_chars() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_special_headings.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let titles: Vec<&str> = exported
    .headings
    .iter()
    .map(|heading| heading.title.as_str())
    .collect();
  assert!(
    titles.contains(&"Version v1.2.3"),
    "dots preserved: {titles:?}"
  );
  assert!(
    titles.contains(&"Key: Value Pairs"),
    "colon preserved: {titles:?}"
  );
  assert!(
    titles.contains(&"C++ and C#"),
    "plus and hash preserved: {titles:?}"
  );
  assert!(
    titles.contains(&"node.js vs Deno"),
    "dots preserved: {titles:?}"
  );
}

#[test]
fn export_html_should_heading_with_inline_markup() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_special_headings.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported.content.contains(r#"href="https://example.com""#),
    r"heading should contain rendered link:
{}",
    exported.content
  );
  assert!(
    exported.content.contains("`def1`"),
    r"heading should preserve inline code in link:
{}",
    exported.content
  );
  assert!(
    exported.content.contains("<strong>bold heading</strong>"),
    r"heading should contain rendered bold:
{}",
    exported.content
  );
}

#[test]
fn export_html_should_inline_markup() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains("<strong>bold</strong>"));
  assert!(exported.content.contains("<em>italic</em>"));
  assert!(
    exported
      .content
      .contains("<strong><em>bold italic</em></strong>")
  );
  assert!(exported.content.contains("<s>strikethrough</s>"));
}

#[test]
fn export_html_should_inline_code() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains("<code>inline code</code>"));
}

#[test]
fn export_html_should_code_block_placeholder() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains(
    r#"<pre class="td-code-placeholder" data-lang="python" data-meta="python"><code>print(&quot;hello&quot;)"#
  ));
  assert!(exported.content.contains(
    r#"<pre class="td-code-placeholder" data-lang="js" data-meta="js{1,3}"><code>const x = 1;"#
  ));
}

#[test]
fn export_html_should_code_block_with_title() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains(r#"data-title="config.ts""#));
}

#[test]
fn export_html_should_code_block_with_line_numbers() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains(r#"data-line-numbers="5""#));
}

#[test]
fn export_html_should_inline_math_placeholder() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported
      .content
      .contains(r#"<span class="td-math-inline">E = mc^2</span>"#)
  );
}

#[test]
fn export_html_should_math_block_placeholder() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported
      .content
      .contains(r#"<div class="td-math-block">\int_0^\infty e^{-x^2} dx"#)
  );
}

#[test]
fn export_html_should_blockquote() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains(
    r"<blockquote>
<p>blockquote line</p>
</blockquote>"
  ));
}

#[test]
fn export_html_should_table() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains(r#"<table tabindex="0">"#));
  assert!(exported.content.contains("<th>"));
  assert!(exported.content.contains("Col1"));
  assert!(exported.content.contains("Col2"));
  assert!(exported.content.contains("<td>"));
  let th_count = exported.content.matches("<th>").count();
  let td_count = exported.content.matches("<td>").count();
  assert_eq!(th_count, 2, "should have 2 header cells");
  assert_eq!(td_count, 2, "should have 2 data cells");
}

#[test]
fn export_html_should_table_inline_code() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_table_inline_code.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported.content.contains("<code>_type</code>"),
    "inline code _type should be preserved in table cell: {}",
    exported.content
  );
  assert!(
    exported.content.contains("<code>_label</code>"),
    "inline code _label should be preserved: {}",
    exported.content
  );
  assert!(
    exported.content.contains("<code>_content</code>"),
    "inline code _content should be preserved: {}",
    exported.content
  );
  assert!(
    exported.content.contains("<code>icon.rocket</code>"),
    "inline code icon.rocket should be preserved: {}",
    exported.content
  );
}

#[test]
fn export_html_should_bullet_list() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains(
    r"<ul>
<li>"
  ));
  assert!(exported.content.contains("bullet one"));
  assert!(exported.content.contains("bullet two"));
}

#[test]
fn export_html_should_ordered_list() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains(
    r"<ol>
<li>"
  ));
  assert!(exported.content.contains("ordered one"));
}

#[test]
fn export_html_should_no_raw_markdown() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(!exported.content.contains(
    r"
> "
  ));
  assert!(!exported.content.contains(
    r"
- "
  ));
  assert!(!exported.content.contains(
    r"
1. "
  ));
  assert!(!exported.content.contains("**"));
  assert!(!exported.content.contains("~~"));
}

#[test]
fn export_html_should_heading_slugs_unique() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let slugs: Vec<&str> = exported
    .headings
    .iter()
    .map(|heading| heading.slug.as_str())
    .collect();
  let mut deduped = slugs.clone();
  deduped.sort();
  deduped.dedup();
  assert_eq!(
    slugs.len(),
    deduped.len(),
    "slugs should be unique: {:?}",
    slugs
  );
}

#[test]
fn export_html_should_nested_bullet_list() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "nested_list.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert_eq!(
    exported.content,
    r##"<ul>
<li>
<p><strong><LucideIcon name="arrow-up-right" class="td-external-link-icon" /><a href="https://github.com/huydo862003/typerighter" class="td-external-link" target="_blank" rel="noopener noreferrer">typerighter</a></strong>: A typed content framework.</p>
<ul>
<li>
<p>Somewhat stabilized with lots of optimizations!</p>
</li>
<li>
<p><code>npm</code> package: <LucideIcon name="arrow-up-right" class="td-external-link-icon" /><a href="https://www.npmjs.com/package/typerighter" class="td-external-link" target="_blank" rel="noopener noreferrer">npm</a></p>
</li>
<li>
<p>documentation: <LucideIcon name="arrow-up-right" class="td-external-link-icon" /><a href="https://huydo862003.github.io/typerighter" class="td-external-link" target="_blank" rel="noopener noreferrer">docs</a></p>
</li>
</ul>
</li>
<li>
<p><strong><LucideIcon name="arrow-up-right" class="td-external-link-icon" /><a href="https://github.com/huydo862003/sqlingo" class="td-external-link" target="_blank" rel="noopener noreferrer">sqlingo</a></strong>: Porting sqlglot to TypeScript.</p>
<ul>
<li>
<p>Stabilized &amp; Synced with sqlglot version 30.0.0.</p>
</li>
<li>
<p><code>npm</code> package: <LucideIcon name="arrow-up-right" class="td-external-link-icon" /><a href="https://www.npmjs.com/package/sqlingo" class="td-external-link" target="_blank" rel="noopener noreferrer">npm</a></p>
</li>
<li>
<p>documentation: <LucideIcon name="arrow-up-right" class="td-external-link-icon" /><a href="https://huydo862003.github.io/sqlingo/" class="td-external-link" target="_blank" rel="noopener noreferrer">docs</a></p>
</li>
</ul>
</li>
</ul>
"##
  );
}
