//! Public types for resource export results

use std::collections::BTreeMap;

use crate::integrations::export::content::html::ExportedHeading;

/// Structured export result for markdown output
#[derive(serde::Serialize)]
pub struct ExportedResourceMarkdown {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub schema: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub label: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub icon: Option<ExportedIcon>,
  /// Frontmatter fields as a JSON object
  pub header: serde_json::Value,
  /// Commonmark-compatible markdown body
  pub content: String,
  /// File timestamps
  pub metadata: ExportedFileMetadata,
}

/// Exported page icon
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct ExportedIcon {
  /// Lucide icon name
  pub name: String,
}

/// File timestamps exported alongside a resource
#[derive(serde::Serialize, Clone)]
pub struct ExportedFileMetadata {
  /// Last modification time as seconds since UNIX epoch
  pub mtime_secs: u64,
  /// Creation time as seconds since UNIX epoch
  pub ctime_secs: u64,
}

/// SEO fields from the _meta builtin field
#[derive(serde::Serialize, Clone, Default)]
pub struct ExportedSeoMeta {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub image: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub lang: Option<String>,
}

/// SSG flags from the _ssg builtin field
#[derive(serde::Serialize, Clone)]
pub struct ExportedSsgFlags {
  pub show_in_sidebar: bool,
  pub show_in_search: bool,
  pub crawlable: bool,
}

impl Default for ExportedSsgFlags {
  fn default() -> Self {
    Self {
      show_in_sidebar: true,
      show_in_search: true,
      crawlable: true,
    }
  }
}

/// Structured export result with HTML content and extracted headings
#[derive(serde::Serialize)]
pub struct ExportedResourceHtml {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub schema: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub label: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub icon: Option<ExportedIcon>,
  /// Frontmatter fields as a JSON object
  pub header: serde_json::Value,
  /// HTML body with placeholders for code/math post-processing
  pub content: String,
  pub headings: Vec<ExportedHeading>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<String>,
  /// File timestamps
  pub metadata: ExportedFileMetadata,
  /// SEO fields from the _meta builtin field
  #[serde(skip_serializing_if = "Option::is_none")]
  pub seo_metadata: Option<ExportedSeoMeta>,
  /// Plain-text excerpt from the first paragraph, used as description fallback
  #[serde(skip_serializing_if = "Option::is_none")]
  pub excerpt: Option<String>,
  /// SSG flags from the _ssg builtin field
  #[serde(flatten)]
  pub ssg_flags: ExportedSsgFlags,
  /// Component resources extracted from the page body
  #[serde(skip_serializing_if = "Vec::is_empty")]
  pub resources: Vec<ExportedComponentResource>,
}

#[derive(Debug, Clone, serde::Serialize, Default)]
pub struct ExportedComponentResource {
  #[serde(rename = "type")]
  pub component_type: String,
  pub fields: BTreeMap<String, serde_json::Value>,
}

/// Content listing entry: includes header for filtering, no body
pub struct ExportedResourceSummary {
  pub schema: Option<String>,
  pub label: Option<String>,
  pub icon: Option<ExportedIcon>,
  pub header: serde_json::Value,
  pub excerpt: Option<String>,
  pub metadata: ExportedFileMetadata,
}

/// Lightweight sidebar nav entry: no header or body
pub struct ExportedResourceNav {
  pub schema: Option<String>,
  pub label: Option<String>,
  pub icon: Option<ExportedIcon>,
  pub metadata: ExportedFileMetadata,
  pub excerpt: Option<String>,
}
