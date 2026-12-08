use super::super::export_page_resource_html;
use crate::tests::utils::fixture::load_vault_fixture;

#[test]
fn export_html_should_highlight() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "highlight_and_comment.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("<mark>highlighted text</mark>"),
    "should render ==text== as <mark>: {content}"
  );
}

#[test]
fn export_html_should_highlight_nested_bold() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "highlight_and_comment.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("<mark><strong>bold highlight</strong></mark>"),
    "should render ==**bold**== as <mark><strong>: {content}"
  );
}

#[test]
fn export_html_should_comment_stripped() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "highlight_and_comment.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    !content.contains("hidden comment"),
    "%%comment%% should be stripped from HTML: {content}"
  );
  assert!(
    content.contains("Before"),
    "text before comment should be present: {content}"
  );
  assert!(
    content.contains("after visible"),
    "text after comment should be present: {content}"
  );
}

#[test]
fn export_html_should_footnote_multiple_refs_same_label() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "footnotes.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  // Both [^1] and [^note] should have refs
  assert!(
    content.contains("[1]</a></sup>"),
    "should have footnote ref [1]: {content}"
  );
  assert!(
    content.contains("[2]</a></sup>"),
    "should have footnote ref [2]: {content}"
  );
}

#[test]
fn export_html_should_footnote_backref() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "footnotes.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("td-footnote-backref"),
    "footnotes should have backref links: {content}"
  );
}
