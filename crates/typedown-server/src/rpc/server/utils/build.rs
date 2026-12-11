use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::members::schema_members;
use typedown_lang::db::derived::name_resolver::resolution_index::find_transitive_referrers;
use typedown_lang::db::types::{CustomComponentEntry, File, Project, SymbolKind};
use typedown_lang::integrations::export::{
  export_component_resources, export_page_resource_nav, export_ssg_flags, resolve_schema_label,
};
use typedown_types::path::normalize_path;

use crate::rpc::contract::*;

pub fn build_sidebar_item(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  relative: &str,
) -> Option<TdSidebarItem> {
  let nav = export_page_resource_nav(db, project, file)?;
  let schema_label = get_schema_label(db, project, nav.schema.as_deref());
  let flags = export_ssg_flags(db, project, file);
  Some(TdSidebarItem {
    filepath: relative.to_string(),
    schema: nav.schema,
    schema_label,
    label: nav.label,
    icon: nav.icon.map(|icon| TdIcon { name: icon.name }),
    excerpt: nav.excerpt,
    file_metadata: TdFileMetadata {
      mtime_secs: nav.metadata.mtime_secs,
      ctime_secs: nav.metadata.ctime_secs,
    },
    ssg: TdSsgFlags {
      show_in_sidebar: flags.show_in_sidebar,
      show_in_search: flags.show_in_search,
      crawlable: flags.crawlable,
    },
  })
}

pub fn get_schema_label(
  db: &TypedownDatabase,
  project: Project,
  schema: Option<&str>,
) -> Option<String> {
  let name = schema?;
  let members = schema_members(db, project);
  let symbol = members.value(db).members.clone().get(name).copied()?;
  if let SymbolKind::UserDefinedSchema(_, file) = symbol.value(db).kind.clone() {
    Some(resolve_schema_label(db, project, file))
  } else {
    None
  }
}

pub fn build_site_config(db: &TypedownDatabase, project: Project) -> TdSiteConfig {
  let config = get_vault_config(db, project);
  let root = project.value(db).root_dir.clone();
  let root_dir = config.value(db).root_dir.clone();
  let base_path = config.value(db).base_path.clone();

  let root_dir_rel = normalize_path(root_dir.strip_prefix(&*root).unwrap_or(&root_dir));

  TdSiteConfig {
    version: config.value(db).version.clone().to_string(),
    base_path: base_path.to_string(),
    origin: config.value(db).origin.clone().clone(),
    lang: config.value(db).lang.clone().to_string(),
    root_dir: root_dir_rel,
    site_title: config.value(db).site_title.clone().to_string(),
    site_description: config.value(db).site_description.clone().to_string(),
    repo: config
      .value(db)
      .repo_url
      .clone()
      .as_ref()
      .map(|url| TdRepoConfig {
        url: url.clone(),
        root: config
          .value(db)
          .repo_root
          .clone()
          .clone()
          .unwrap_or_default(),
      }),
    author: config.value(db).author.clone().clone(),
    license: config.value(db).license.clone().clone(),
    public_dir: config.value(db).public_dir.clone().to_string(),
    nav: config
      .value(db)
      .nav_items
      .clone()
      .iter()
      .map(|(title, link, icon)| TdNavItem {
        title: title.clone(),
        link: link.clone(),
        icon: icon.clone(),
      })
      .collect(),
    components: config
      .value(db)
      .component_entries
      .clone()
      .iter()
      .map(|declaration| match declaration {
        CustomComponentEntry::Dir { path } => TdComponentEntry::Dir { path: path.clone() },
        CustomComponentEntry::Explicit { name, source } => TdComponentEntry::Explicit {
          name: name.clone(),
          source: source.clone(),
        },
      })
      .collect(),
    layout: config
      .value(db)
      .layout
      .clone()
      .map(|layout| TdCustomLayout {
        component: layout.component,
        slots: layout.slots.into_iter().collect(),
        not_found: layout.not_found,
      }),
  }
}

// Extract component resources for a single file, serialized as JSON values
pub fn collect_file_component_resources(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  relative: &str,
) -> Vec<serde_json::Value> {
  export_component_resources(db, project, file)
    .into_iter()
    .map(|resource| {
      serde_json::json!({
        "type": resource.component_type,
        "filepath": relative,
        "fields": resource.fields,
      })
    })
    .collect()
}

// Collect vault-relative paths of files that transitively reference the given file
pub fn collect_affected_files(
  db: &TypedownDatabase,
  project: Project,
  changed_path: &std::path::Path,
  root_dir: &std::path::Path,
) -> Vec<String> {
  let changed_file = match project.value(db).files.clone().get(changed_path) {
    Some(file) => *file,
    None => return vec![],
  };
  find_transitive_referrers(db, project, changed_file)
    .into_iter()
    .filter_map(|file| {
      let path = file.value(db).handle.clone().path()?.clone();
      path.strip_prefix(root_dir).ok().map(normalize_path)
    })
    .collect()
}
