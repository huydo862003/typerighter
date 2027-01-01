//! Extract frontmatter (header, schema, label, icon, seo, excerpt) from resource files

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::get_vault_config::get_vault_config;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::derived::obj_system::TdStaticTyp;
use crate::db::types::{File, FileHandle, Project, TdObjEnum, TdRuntimeObj};
use crate::db::utils::is_external_url;
use crate::db::utils::prepend_base_path;
use crate::integrations::bindings::serialize::serialize_value;
use crate::integrations::export::types::*;
use crate::integrations::export::utils::extract_plain_text;
use crate::syntax::ast::{AstNode, MdBody, SourceFile};
use crate::syntax::red::RedNode;
use crate::syntax::syntax_kind::SyntaxKind;
use typedown_types::istr::IStr;

pub use crate::db::derived::name_resolver::file_symbol::file_symbol;

// Shared fields extracted before body rendering
pub(crate) struct ResourceFields {
  pub schema: Option<String>,
  pub label: Option<String>,
  pub icon: Option<ExportedIcon>,
  pub seo_metadata: Option<ExportedSeoMeta>,
  pub ssg_flags: ExportedSsgFlags,
  pub header: serde_json::Value,
  pub metadata: ExportedFileMetadata,
  pub excerpt: Option<String>,
  pub body: MdBody,
}

// Fields for binary asset files (no body, schema is always blob type)
pub(crate) struct BlobFields {
  pub header: serde_json::Value,
  pub metadata: ExportedFileMetadata,
}

#[allow(clippy::large_enum_variant)]
pub(crate) enum ResourceKind {
  Blob(BlobFields),
  Content(ResourceFields),
}

/// Export a content listing entry (no body, includes header)
pub fn export_page_resource_summary(
  db: &TypedownDatabase,
  project: Project,
  file: File,
) -> Option<ExportedResourceSummary> {
  match extract_resource(db, project, file)? {
    ResourceKind::Blob(_) => None,
    ResourceKind::Content(fields) => Some(ExportedResourceSummary {
      schema: fields.schema,
      label: fields.label,
      icon: fields.icon,
      header: fields.header,
      excerpt: fields.excerpt,
      metadata: fields.metadata,
    }),
  }
}

/// Extract SSG flags from the _ssg builtin field
pub fn export_ssg_flags(db: &TypedownDatabase, project: Project, file: File) -> ExportedSsgFlags {
  let Some(symbol) = file_symbol(db, project, file).value(db).value else {
    return ExportedSsgFlags::default();
  };
  let Some(obj) = evaluate_resource(db, symbol).value(db).value.clone() else {
    return ExportedSsgFlags::default();
  };
  let Some(ssg_obj) = obj.get_builtin_field(db, IStr::constant_builtin_ssg()) else {
    return ExportedSsgFlags::default();
  };
  if ssg_obj.is_td_null_obj() {
    return ExportedSsgFlags::default();
  }

  let extract_bool = |key: IStr| -> bool {
    ssg_obj
      .get_owned_field(db, key)
      .and_then(|field| {
        field
          .as_td_bool_obj()
          .map(|bool_obj| bool_obj.value(db).value)
      })
      .unwrap_or(true)
  };

  ExportedSsgFlags {
    show_in_sidebar: extract_bool(IStr::constant_show_in_sidebar()),
    show_in_search: extract_bool(IStr::constant_show_in_search()),
    crawlable: extract_bool(IStr::constant_crawlable()),
  }
}

/// Export a lightweight sidebar nav entry (no header or body)
pub fn export_page_resource_nav(
  db: &TypedownDatabase,
  project: Project,
  file: File,
) -> Option<ExportedResourceNav> {
  match extract_resource(db, project, file)? {
    ResourceKind::Blob(_) => None,
    ResourceKind::Content(fields) => Some(ExportedResourceNav {
      schema: fields.schema,
      label: fields.label,
      icon: fields.icon,
      metadata: fields.metadata,
      excerpt: fields.excerpt,
    }),
  }
}

/// Extract the resource kind and fields for a file, returning None for schema files.
pub(crate) fn extract_resource(
  db: &TypedownDatabase,
  project: Project,
  file: File,
) -> Option<ResourceKind> {
  let symbol = file_symbol(db, project, file).value(db).value?;
  if symbol.value(db).kind.is_schema() {
    return None;
  }

  let metadata = export_file_metadata(&file.value(db).handle);

  let obj = evaluate_resource(db, symbol).value(db).value.clone();

  if let Some(ref obj) = obj
    && obj.as_td_blob_obj().is_some()
  {
    return Some(ResourceKind::Blob(BlobFields {
      header: serialize_value(db, project, obj),
      metadata,
    }));
  }

  let (schema, header, label, icon, seo_metadata, ssg_flags) = if let Some(ref obj) = obj {
    let schema = if let Some(schema_obj) = obj.as_td_schema_obj() {
      Some(schema_obj.value(db).schema.display_name(db))
    } else if obj.as_td_product_obj().is_some() || obj.as_td_dict_obj().is_some() {
      None
    } else {
      return None;
    };

    let mut header = serialize_value(db, project, obj);
    // Strip _-prefixed keys and nulls from fields
    if let serde_json::Value::Object(ref mut map) = header {
      if let Some(serde_json::Value::Object(fields)) = map.get_mut("fields") {
        fields.retain(|key, value| !key.starts_with('_') && !value.is_null());
      } else {
        map.retain(|key, value| !key.starts_with('_') && !value.is_null());
      }
    }

    // _label is typed string | null, but the value may be coerced to a date/time obj
    // (e.g. "2026-11-19"), so fall back to to_display_string to avoid losing the label
    let label = obj
      .get_builtin_field(db, IStr::constant_builtin_label())
      .map(|field| {
        field
          .as_td_string_obj()
          .map(|string| string.value(db).value.as_str().to_string())
          .unwrap_or_else(|| field.to_display_string(db))
      });
    let icon = obj
      .get_builtin_field(db, IStr::constant_builtin_icon())
      .and_then(|obj| {
        obj.as_td_icon_obj().map(|icon| ExportedIcon {
          name: icon.value(db).lucide_name.as_str().to_string(),
        })
      });

    let seo_metadata = export_seo_metadata(db, project, obj);
    let ssg_flags = export_ssg_flags(db, project, file);

    (schema, header, label, icon, seo_metadata, ssg_flags)
  } else {
    (
      None,
      serde_json::Value::Object(Default::default()),
      None,
      None,
      None,
      ExportedSsgFlags::default(),
    )
  };

  let parse_result = parse_file(db, project, file);
  let root = parse_result.value(db).ast.node.clone();
  let source_file = SourceFile::cast(root)?;
  let body = source_file.body()?;

  let excerpt = obj
    .as_ref()
    .and_then(|obj| {
      obj
        .get_owned_field(db, IStr::constant_description())
        .and_then(|field| {
          field
            .as_td_string_obj()
            .map(|string| string.value(db).value.as_str().to_string())
        })
        .or_else(|| {
          obj
            .get_owned_field(db, IStr::constant_summary())
            .and_then(|field| {
              field
                .as_td_string_obj()
                .map(|string| string.value(db).value.as_str().to_string())
            })
        })
        .filter(|string| !string.is_empty())
    })
    .or_else(|| export_body_excerpt(body.syntax()));

  Some(ResourceKind::Content(ResourceFields {
    schema,
    label,
    icon,
    seo_metadata,
    ssg_flags,
    header,
    metadata,
    excerpt,
    body,
  }))
}

pub(crate) fn export_file_metadata(handle: &FileHandle) -> ExportedFileMetadata {
  let meta = handle.metadata();
  ExportedFileMetadata {
    mtime_secs: meta.mtime_epoch_secs(),
    ctime_secs: meta.ctime_epoch_secs(),
  }
}

fn export_seo_metadata(
  db: &TypedownDatabase,
  project: Project,
  obj: &TdObjEnum,
) -> Option<ExportedSeoMeta> {
  let meta_obj = obj.get_builtin_field(db, IStr::constant_builtin_meta())?;

  if meta_obj.is_td_null_obj() {
    return None;
  }

  let title = meta_obj
    .get_owned_field(db, IStr::constant_title())
    .and_then(|obj| {
      obj
        .as_td_string_obj()
        .map(|string| string.value(db).value.as_str().to_string())
    });
  let description = meta_obj
    .get_owned_field(db, IStr::constant_description())
    .and_then(|obj| {
      obj
        .as_td_string_obj()
        .map(|string| string.value(db).value.as_str().to_string())
    });
  let image = meta_obj
    .get_owned_field(db, IStr::constant_image())
    .and_then(|obj| {
      obj.as_td_string_obj().map(|string| {
        let raw = string.value(db).value.as_str().to_string();
        if is_external_url(&raw) || raw.starts_with('/') {
          raw
        } else {
          let config = get_vault_config(db, project);
          prepend_base_path(&config.value(db).base_path, &raw)
        }
      })
    });

  let lang = meta_obj
    .get_owned_field(db, IStr::constant_lang())
    .and_then(|obj| {
      obj
        .as_td_string_obj()
        .map(|string| string.value(db).value.as_str().to_string())
    });

  if title.is_none() && description.is_none() && image.is_none() && lang.is_none() {
    return None;
  }

  Some(ExportedSeoMeta {
    title,
    description,
    image,
    lang,
  })
}

fn export_body_excerpt(node: &RedNode) -> Option<String> {
  fn find_first_paragraph(node: &RedNode) -> Option<RedNode> {
    for child in node.children() {
      if child.kind() == SyntaxKind::MdParagraph {
        return Some(child);
      }
      if let Some(found) = find_first_paragraph(&child) {
        return Some(found);
      }
    }
    None
  }

  find_first_paragraph(node)
    .map(|paragraph| extract_plain_text(&paragraph))
    .filter(|string| !string.is_empty())
}

#[cfg(test)]
mod tests;
