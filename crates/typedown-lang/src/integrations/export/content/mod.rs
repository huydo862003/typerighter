//! Export resource content as markdown or HTML (with Vue component support)

pub mod html;
pub mod image;
pub mod markdown;
pub mod media;

use crate::db::TypedownDatabase;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::{File, Project, TdBlobTyp};
use crate::integrations::export::frontmatter::{ResourceKind, extract_resource};
use crate::integrations::export::types::*;

/// Export a resource file as structured header and CommonMark body
pub fn export_page_resource_markdown(
  db: &TypedownDatabase,
  project: Project,
  file: File,
) -> Option<ExportedResourceMarkdown> {
  match extract_resource(db, project, file)? {
    ResourceKind::Blob(blob) => Some(ExportedResourceMarkdown {
      schema: Some(TdBlobTyp::get(db).display_name(db)),
      label: None,
      icon: None,
      header: blob.header,
      content: String::new(),
      metadata: blob.metadata,
    }),
    ResourceKind::Content(fields) => {
      let content = markdown::export_markdown_body(db, project, file, &fields.body);
      Some(ExportedResourceMarkdown {
        schema: fields.schema,
        label: fields.label,
        icon: fields.icon,
        header: fields.header,
        content,
        metadata: fields.metadata,
      })
    }
  }
}

/// Export a resource file as structured header and HTML body (with Vue components).
pub fn export_page_resource_html(
  db: &TypedownDatabase,
  project: Project,
  file: File,
) -> Option<ExportedResourceHtml> {
  match extract_resource(db, project, file)? {
    ResourceKind::Blob(blob) => Some(ExportedResourceHtml {
      schema: Some(TdBlobTyp::get(db).display_name(db)),
      label: None,
      icon: None,
      header: blob.header,
      content: String::new(),
      headings: Vec::new(),
      title: None,
      metadata: blob.metadata,
      seo_metadata: None,
      excerpt: None,
      ssg_flags: ExportedSsgFlags::default(),
      resources: Vec::new(),
    }),
    ResourceKind::Content(fields) => {
      let content = html::export_html_body(db, project, file, &fields.body);
      Some(ExportedResourceHtml {
        schema: fields.schema,
        label: fields.label,
        icon: fields.icon,
        header: fields.header,
        content: content.html,
        headings: content.headings,
        title: content.title,
        metadata: fields.metadata,
        seo_metadata: fields.seo_metadata,
        excerpt: fields.excerpt,
        ssg_flags: fields.ssg_flags,
        resources: content.resources,
      })
    }
  }
}

/// Extract component resources from a page without generating HTML
pub fn export_component_resources(
  db: &TypedownDatabase,
  project: Project,
  file: File,
) -> Vec<ExportedComponentResource> {
  let Some(ResourceKind::Content(fields)) = extract_resource(db, project, file) else {
    return Vec::new();
  };
  let content = html::export_html_body(db, project, file, &fields.body);
  content.resources
}

#[cfg(test)]
mod tests;
