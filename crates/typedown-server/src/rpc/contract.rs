use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Server-defined JSON-RPC error code for query cancellation
/// NOTE: -32000 to -32099 are server-reserved in JSON-RPC
pub const CANCELLED_ERROR_CODE: i32 = -32002;

/* JSON-RPC method names */

pub const METHOD_REQUEST_FILE: &str = "typedown_build.request_file";
pub const METHOD_REQUEST_FILES: &str = "typedown_build.request_files";
pub const METHOD_LIST_VAULT: &str = "typedown_build.list_vault";
pub const METHOD_LIST_FILES_GROUPED_BY_SCHEMA: &str = "typedown_build.list_files_grouped_by_schema";
pub const METHOD_LIST_SIDEBAR: &str = "typedown_build.list_sidebar";
pub const METHOD_LIST_SCHEMAS: &str = "typedown_build.list_schemas";
pub const METHOD_GET_SCHEMA: &str = "typedown_build.get_schema";
pub const METHOD_GET_VERSION: &str = "typedown_build.get_version";
pub const METHOD_GET_CONFIG: &str = "typedown_build.get_config";
pub const METHOD_LIST_COMPONENT_RESOURCES: &str = "typedown_build.list_component_resources";
pub const METHOD_LINK_GRAPH: &str = "typedown_build.link_graph";
pub const METHOD_CHECK_VAULT: &str = "typedown_build.check_vault";
pub const METHOD_FORMAT_FILE: &str = "typedown_build.format_file";

/* Benchmark-only methods */

/// Build every content file in the vault (benchmark only)
pub const METHOD_BENCHMARK_BUILD_ALL: &str = "typedown_benchmark.build_all";

/* JSON-RPC notification names (server -> client) */

pub const NOTIF_CONTENT_BODY_CHANGED: &str = "typedown_build.content_body_changed";
pub const NOTIF_CONTENT_METADATA_CHANGED: &str = "typedown_build.content_metadata_changed";
pub const NOTIF_CONTENT_CREATED: &str = "typedown_build.content_created";
pub const NOTIF_CONTENT_DELETED: &str = "typedown_build.content_deleted";
pub const NOTIF_SCHEMA_CHANGED: &str = "typedown_build.schema_changed";
pub const NOTIF_SCHEMA_DELETED: &str = "typedown_build.schema_deleted";
pub const NOTIF_CONFIG_CHANGED: &str = "typedown_build.config_changed";
pub const NOTIF_COMPONENT_CONTRACT_CHANGED: &str = "typedown_build.component_contract_changed";

/* RPC error types */

pub struct RpcError {
  pub code: i32,
  pub message: String,
}

impl RpcError {
  pub fn invalid_params(message: impl Into<String>) -> Self {
    Self {
      code: lsp_server::ErrorCode::InvalidParams as i32,
      message: message.into(),
    }
  }
}

pub type RpcResult<T> = Result<T, RpcError>;

/* RPC request params and results */

/// Repository configuration, normalized from string or object form
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdRepoConfig {
  /// Repository URL (e.g. "https://github.com/user/repo")
  pub url: String,
  /// Path from the git root to the typedown.yaml directory (e.g. "docs")
  pub root: String,
}

/// A custom layout config
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdCustomLayout {
  pub component: Option<String>,
  pub slots: HashMap<String, String>,
  pub not_found: Option<String>,
}

/// Site-wide configuration derived from typedown.yaml
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdSiteConfig {
  pub version: String,
  /// URL base path (e.g. "/" or "/docs")
  pub base_path: String,
  /// Absolute site URL (e.g. "https://example.com")
  pub origin: Option<String>,
  /// HTML lang attribute (default "en")
  pub lang: String,
  /// Vault root directory path relative to the project root
  pub root_dir: String,
  /// Site title from typedown.yaml
  pub site_title: String,
  /// Site description from typedown.yaml
  pub site_description: String,
  /// Repository config from typedown.yaml (normalized to object)
  pub repo: Option<TdRepoConfig>,
  /// Site author from typedown.yaml
  pub author: Option<String>,
  /// License name from typedown.yaml
  pub license: Option<String>,
  pub public_dir: String,
  pub nav: Vec<TdNavItem>,
  /// Custom component entries from theme.components
  pub components: Vec<TdComponentEntry>,
  /// Custom layout
  pub layout: Option<TdCustomLayout>,
}

/// A component entry: either a folder to scan or an explicit name-to-source mapping
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TdComponentEntry {
  /// Folder path scanned for .vue files
  Dir { path: String },
  /// Explicit component with name and source path
  Explicit { name: String, source: String },
}

/// Navigation link from typedown.yaml
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdNavItem {
  pub title: String,
  pub link: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub icon: Option<String>,
}

/// Lightweight summary of a content file (no body content)
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdContentSummary {
  /// File path relative to the vault root
  pub filepath: String,
  /// Schema type name
  #[serde(skip_serializing_if = "Option::is_none")]
  pub schema: Option<String>,
  /// Human-readable schema label
  #[serde(skip_serializing_if = "Option::is_none")]
  pub schema_label: Option<String>,
  /// Display label
  #[serde(skip_serializing_if = "Option::is_none")]
  pub label: Option<String>,
  /// Page icon
  #[serde(skip_serializing_if = "Option::is_none")]
  pub icon: Option<TdIcon>,
  /// Frontmatter header as JSON
  pub header: serde_json::Value,
  /// First paragraph of the body content
  #[serde(skip_serializing_if = "Option::is_none")]
  pub excerpt: Option<String>,
  /// File metadata
  pub file_metadata: TdFileMetadata,
}

/// Lightweight sidebar item (no header/content/excerpt)
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TdSidebarItem {
  pub filepath: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub schema: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub schema_label: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub label: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub icon: Option<TdIcon>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub excerpt: Option<String>,
  pub file_metadata: TdFileMetadata,
  pub ssg: TdSsgFlags,
}

/// SSG visibility flags from the _ssg builtin field
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TdSsgFlags {
  pub show_in_sidebar: bool,
  pub show_in_search: bool,
  pub crawlable: bool,
}

/// Structured build result: header (frontmatter), HTML content, and extracted headings
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdBuiltResource {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub schema: Option<String>,
  /// Human-readable schema label
  #[serde(skip_serializing_if = "Option::is_none")]
  pub schema_label: Option<String>,
  /// Display label
  #[serde(skip_serializing_if = "Option::is_none")]
  pub label: Option<String>,
  /// Page icon
  #[serde(skip_serializing_if = "Option::is_none")]
  pub icon: Option<TdIcon>,
  pub header: serde_json::Value,
  /// HTML body with placeholders for code/math post-processing
  pub content: String,
  /// Headings extracted during HTML emission
  pub headings: Vec<TdHeading>,
  /// Page title extracted from the first h1
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<String>,
  /// Plain-text excerpt from the first body paragraph
  #[serde(skip_serializing_if = "Option::is_none")]
  pub excerpt: Option<String>,
  /// File metadata
  pub file_metadata: TdFileMetadata,
  /// SEO metadata from _meta builtin
  #[serde(skip_serializing_if = "Option::is_none")]
  pub seo_metadata: Option<TdSeoMeta>,
  /// Whether the page appears in the sidebar
  pub show_in_sidebar: bool,
  /// Whether the page appears in client-side search
  pub show_in_search: bool,
  /// Whether search engines should index this page
  pub crawlable: bool,
}

/// SEO fields from the _meta builtin field
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdSeoMeta {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub title: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub image: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub lang: Option<String>,
}

/// Heading extracted from page content
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdHeading {
  pub level: u32,
  pub title: String,
  pub title_html: String,
  pub slug: String,
}

/// Page icon
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct TdIcon {
  /// Lucide icon name
  pub name: String,
}

/// File metadata
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TdFileMetadata {
  /// Last modification time as seconds since UNIX epoch
  pub mtime_secs: u64,
  /// Creation time as seconds since UNIX epoch
  pub ctime_secs: u64,
}

/// Schema metadata
#[derive(Serialize, Deserialize, Clone)]
pub struct TdSchemaInfo {
  pub schema: String,
  pub label: String,
  pub properties: serde_json::Value,
}

/* Formatting */

/// Result of formatting a single file
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdFormatResult {
  /// Full formatted file content (frontmatter + body)
  pub content: String,
  /// Whether the content changed
  pub changed: bool,
}

/* Diagnostics */

/// A single diagnostic item with location and message
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdDiagnosticItem {
  /// File path relative to the vault root
  pub filepath: String,
  /// 1-based line number
  pub line: u32,
  /// 1-based column number
  pub column: u32,
  /// "error" or "warning"
  pub severity: String,
  /// Kebab-case diagnostic code (e.g. "duplicate-key", "missing-required-field")
  pub code: String,
  /// Human-readable message
  pub message: String,
}

/// Result of checking all vault files for diagnostics
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdDiagnosticReport {
  pub diagnostics: Vec<TdDiagnosticItem>,
  pub file_count: u32,
  pub error_count: u32,
  pub warning_count: u32,
}

/* Subscription notifications */

/// Body-only edit: frontmatter unchanged, only body content was modified
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdContentBodyNotification {
  pub filepath: String,
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub affected_files: Vec<String>,
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub component_resources: Vec<serde_json::Value>,
}

/// Frontmatter changed: sidebar entry may need updating
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdContentMetadataNotification {
  pub filepath: String,
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub affected_files: Vec<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sidebar: Option<TdSidebarItem>,
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub component_resources: Vec<serde_json::Value>,
}

/// New content file created
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdContentCreatedNotification {
  pub filepath: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub sidebar: Option<TdSidebarItem>,
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub component_resources: Vec<serde_json::Value>,
}

/// Content file deleted (unchanged from before)
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdContentDeletedNotification {
  pub filepath: String,
}

/// Schema file changed: pushes new properties so client avoids refetch
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdSchemaChangedNotification {
  pub schema: String,
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub affected_files: Vec<String>,
  pub label: String,
  pub properties: serde_json::Value,
}

/// Schema file deleted
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TdSchemaDeletedNotification {
  pub schema: String,
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub affected_files: Vec<String>,
}
