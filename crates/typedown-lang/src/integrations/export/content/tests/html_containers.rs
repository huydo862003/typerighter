use super::super::export_page_resource_html;
use crate::tests::utils::fixture::load_vault_fixture;

#[test]
fn export_html_should_callout_container() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains(
    r#"<div class="note td-callout"><p class="td-callout-title td-callout-title-default">NOTE</p>"#
  ));
  assert!(exported.content.contains("<p>callout content</p>"));
}

#[test]
fn export_html_should_code_block_in_callout() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported
      .content
      .contains(r#"<pre class="td-code-placeholder" data-lang="python" data-meta="python"><code>print(&quot;in callout&quot;)"#)
  );
}

#[test]
fn export_html_should_details_container() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported
      .content
      .contains(r#"<div class="details td-callout td-details is-collapsed">"#),
    "details container should use div-based structure"
  );
  assert!(
    exported.content.contains("Click to expand</button>"),
    "details summary should be a button"
  );
  assert!(exported.content.contains("<p>details content</p>"));
}

#[test]
fn export_html_should_container_shorthand() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_container_shorthand.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains(
    r"<toc />
"
  ));
  assert!(exported.content.contains(
    r"<directory-index />
"
  ));
  assert!(exported.content.contains(
    r#"<grid :cols="2" />
"#
  ));
}

#[test]
fn export_html_should_container_empty_named_slot() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_container_empty_slot.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("<template #key>"),
    "should have named slot: {content}"
  );
  assert!(
    content.contains("</template>"),
    "named slot template should be closed: {content}"
  );
  assert!(
    content.contains("</flashcard>"),
    "container should be closed: {content}"
  );
}

#[test]
fn export_html_should_nested_container_indented() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_nested_container.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("<grid"),
    "should contain outer grid component: {content}"
  );
  assert!(
    content.contains("<grid-cell>"),
    "should contain inner grid-cell component: {content}"
  );
  assert!(
    content.contains("</grid-cell>"),
    "grid-cell should be closed: {content}"
  );
  assert!(
    content.contains("<p>Alpha</p>"),
    "first cell content should render: {content}"
  );
  assert!(
    content.contains("<p>Beta</p>"),
    "second cell content should render: {content}"
  );
}

#[test]
fn export_html_should_nested_container_not_indented() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_nested_container_flat.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("<grid-cell>"),
    "should contain grid-cell: {content}"
  );
  assert!(
    content.contains("<p>Alpha</p>"),
    "first cell content should render: {content}"
  );
}

#[test]
fn export_html_should_nested_container_with_props() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "md_nested_container_props.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains(r#":columns="3""#),
    "outer grid should have columns prop: {content}"
  );
  assert!(
    content.contains(r#":col-span="2""#),
    "inner grid-cell should have col-span prop: {content}"
  );
}

#[test]
fn export_should_obsidian_callout_note() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "obsidian_callout.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains(r#"<div class="note td-callout"><p class="td-callout-title td-callout-title-default">NOTE</p>"#),
    "should render > [!note] as callout: {content}"
  );
  assert!(
    content.contains("This is a note callout"),
    "callout body should be present: {content}"
  );
}

#[test]
fn export_should_footnotes() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "footnotes.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content
      .contains(r##"<sup class="td-footnote-ref"><a href="#fn-1" id="fnref-1">[1]</a></sup>"##),
    "should render [^1] as footnote ref: {content}"
  );
  assert!(
    content.contains(
      r##"<sup class="td-footnote-ref"><a href="#fn-note" id="fnref-note">[2]</a></sup>"##
    ),
    "should render [^note] as footnote ref: {content}"
  );
  assert!(
    content.contains(r##"<section class="td-footnotes">"##),
    "should have footnotes section: {content}"
  );
  assert!(
    content.contains(r##"<li id="fn-1">"##),
    "should have footnote definition: {content}"
  );
  assert!(
    content.contains("First footnote definition"),
    "footnote body should be present: {content}"
  );
}

#[test]
fn export_should_obsidian_callout_with_custom_title() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "obsidian_callout.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content
      .contains(r#"<div class="warning td-callout"><p class="td-callout-title">Custom title</p>"#),
    "should render > [!warning] Custom title as callout with custom title: {content}"
  );
}
