use super::super::export_page_resource_html;
use crate::tests::utils::fixture::load_local_vault;

// known emoji renders as Unicode character
#[test]
fn export_html_should_render_known_emoji() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "emoji.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("🚀"),
    "should render :rocket: as rocket emoji: {content}"
  );
  assert!(
    content.contains("❤️"),
    "should render :heart: as heart emoji: {content}"
  );
  assert!(
    content.contains("⭐"),
    "should render :star: as star emoji: {content}"
  );
}

// unknown emoji renders as plain text
#[test]
fn export_html_should_render_unknown_emoji_as_text() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "emoji.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains(":nonexistent:"),
    "should render unknown emoji as plain text: {content}"
  );
}

// colon not followed by valid name stays as text
#[test]
fn export_html_should_preserve_colons_in_text() {
  let (db, project, file) = load_local_vault(file!(), "fixture", "emoji.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("like this:"),
    "trailing colon should be preserved: {content}"
  );
}
