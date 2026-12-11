use std::collections::HashMap;
use std::path::PathBuf;

use super::super::export_page_resource_html;
use crate::db::types::{File, FileHandle, FileMetadata, Project};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::tests::utils::fixture::{load_vault_fixture, load_vault_fixture_at};

#[test]
fn export_html_should_external_link() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(exported.content.contains(
    r#"<LucideIcon name="arrow-up-right" class="td-external-link-icon" /><a href="https://example.com" class="td-external-link" target="_blank" rel="noopener noreferrer">link text</a>"#
  ));
}

#[test]
fn export_html_should_code_in_link_text() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "all_md_elements.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported.content.contains("<code>code</code> in link</a>"),
    "inline code in link should render as <code>code</code> inside <a>: {}",
    exported.content
  );
  assert!(
    !exported.content.contains("`code` in link"),
    "backticks should not appear as raw text in rendered link: {}",
    exported.content
  );
}

#[test]
fn export_html_should_fref_link() {
  let (db, project, file) = load_vault_fixture_at(
    "src/integrations/export/content/tests/fixtures/base_path_vault",
    "with_fref.td",
  );
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported
      .content
      .contains(r#"<a href="/blog/alice" class="td-fref-link">Alice</a>"#)
  );
}

#[test]
fn export_html_should_fref_image() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "with_asset_fref.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported
      .content
      .contains(r#"<img src="/icon.svg" alt="icon" fetchpriority="high" decoding="async">"#)
  );
}

#[test]
fn export_html_should_relative_fref_image() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "subdir/relative_fref.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported.content.contains("<img src=") && exported.content.contains("test.svg"),
    "relative fref should render as img tag: {}",
    exported.content
  );
}

#[test]
fn export_html_should_reference_links() {
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let root = PathBuf::from("/vault");
  let config_path = root.join("typedown.yaml");
  let page_path = root.join("page.td");
  let file = File::new(
    &mut db,
    FileHandle::Content(
      page_path.clone(),
      r#"See [full link][ref] and [collapsed][].

[ref]: https://example.com "Example"
[collapsed]: https://example.org
"#
      .to_string(),
      FileMetadata::default(),
    ),
  );
  let files = HashMap::from([
    (
      config_path.clone(),
      File::new(
        &mut db,
        FileHandle::Content(
          config_path,
          "version: \"1\"\nvault:\n  root_dir: \".\"\n".to_string(),
          FileMetadata::default(),
        ),
      ),
    ),
    (page_path, file),
  ]);
  let project = Project::new(&mut db, root, files, None);
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported
      .content
      .contains(r#"<a href="https://example.com" title="Example" target="_blank" rel="noopener noreferrer">full link</a>"#),
    "expected full reference link in: {}",
    exported.content
  );
  assert!(
    exported.content.contains(
      r#"<a href="https://example.org" target="_blank" rel="noopener noreferrer">collapsed</a>"#
    ),
    "expected collapsed reference link in: {}",
    exported.content
  );
  assert!(
    !exported.content.contains("[ref]:"),
    "reference definition should not be rendered: {}",
    exported.content
  );
}

#[test]
fn export_html_should_linked_image_badge() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "linked_image.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains(r#"<a href="mailto:huydo862003@gmail.com""#),
    "should contain mailto link: {content}",
  );
  assert!(
    content.contains(
      r#"<img src="https://img.shields.io/badge/Email-blue" alt="Email badge" fetchpriority="high" decoding="async">"#
    ),
    "should contain image inside link: {content}",
  );
  assert!(
    !content.contains("LucideIcon"),
    "mailto links should not have arrow icon: {content}",
  );
}

#[test]
fn export_html_should_preserves_external_url() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "url_resolution.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported.content.contains(r#"href="https://example.com""#),
    "external URL should pass through unchanged: {}",
    exported.content
  );
}

#[test]
fn export_html_should_preserves_anchor_url() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "url_resolution.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported.content.contains(r##"href="#section""##),
    "anchor URL should pass through unchanged: {}",
    exported.content
  );
}

#[test]
fn export_html_should_resolves_relative_link() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "url_resolution.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  assert!(
    exported.content.contains(r#"href="/other""#),
    "relative .td link should have .td stripped for browser navigation: {}",
    exported.content
  );
}

#[test]
fn export_html_should_media_with_title() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "media_with_title.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("<figure>"),
    "image with title should be wrapped in <figure>: {content}",
  );
  assert!(
    content.contains(r#"title="The Typedown project logo""#),
    "image should have title attribute: {content}",
  );
  assert!(
    content.contains("<figcaption>The Typedown project logo</figcaption>"),
    "image should have figcaption: {content}",
  );
}

#[test]
fn export_html_should_link_with_title() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "link_with_title.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains(r#"title="Visit Example""#),
    "link should have title attribute: {content}",
  );
  assert!(
    content.contains("href=\"https://example.com"),
    "link should have href: {content}",
  );
}

#[test]
fn export_html_should_github_file_embed() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "github_embed.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("class=\"td-github-placeholder\""),
    "github file URL should emit placeholder: {content}",
  );
  assert!(
    content.contains("data-url=\"https://github.com/vuejs/vite/blob/main/packages/vite/src/node/server/index.ts#L150-L165"),
    "placeholder should have data-url: {content}",
  );
  assert!(
    content.contains("data-label=\"server init\""),
    "placeholder should have data-label from alt text: {content}",
  );
  assert!(
    content.contains("data-title=\"Vite dev server\""),
    "placeholder should have data-title: {content}",
  );
}

#[test]
fn export_html_should_github_gist_embed() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "github_embed.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains("data-url=\"https://gist.github.com/octocat/6cad326836d38bd3a7ae\""),
    "gist URL should emit placeholder with data-url: {content}",
  );
}

// Local images include width and height from file headers
#[test]
fn export_html_should_local_image_dimensions() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "local_image.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains(r#"width="208""#),
    "local SVG image should have width from file: {content}",
  );
  assert!(
    content.contains(r#"height="128""#),
    "local SVG image should have height from file: {content}",
  );
}

// Image with title (figure) also gets dimensions
#[test]
fn export_html_should_image_with_title_has_dimensions() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "media_with_title.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    content.contains(r#"width="208""#),
    "figure image should have width: {content}",
  );
  assert!(
    content.contains(r#"height="128""#),
    "figure image should have height: {content}",
  );
}

// External images should not have width/height (we cannot read remote files)
#[test]
fn export_html_should_external_image_no_dimensions() {
  let (db, project, file) = load_vault_fixture("evaluate/my_vault", "linked_image.td");
  let exported = export_page_resource_html(&db, project, file).expect("should export");
  let content = &exported.content;
  assert!(
    !content.contains(r#"width=""#),
    "external image should not have width attribute: {content}",
  );
}
