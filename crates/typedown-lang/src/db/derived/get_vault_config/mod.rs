//! Tracked query to get the vault configuration from typedown.yaml

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Once;
use typedown_types::istr::IStr;

use typedown_incremental::query_derived;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_config::evaluate_config;
use crate::db::types::derived::obj_system::TdRuntimeObj;
use crate::db::types::{
  CustomComponentEntry, CustomLayoutConfig, Project, TdObjEnum, VaultConfigResult,
};
use crate::syntax::diagnostic::TdDiagnostic;

#[query_derived(TypedownDatabase)]
pub fn get_vault_config<'db>(
  db: &'db TypedownDatabase,
  project: Project,
) -> VaultConfigResult<'db> {
  let root = project.value(db).root_dir.clone();
  let result = evaluate_config(db, project);
  let diagnostics = result.value(db).diagnostics.to_vec();

  let Some(obj) = result.value(db).value.clone() else {
    return empty_config(db, &root, diagnostics);
  };

  let version = get_string_field(db, &obj, IStr::constant_version()).unwrap_or_default();

  // repo: "url" (string shorthand) or repo: { url: "...", root: "..." } (object form)
  let (repo_url, repo_root) = match get_string_field(db, &obj, IStr::constant_repo()) {
    Some(url) => (Some(url), None),
    None => match get_field(db, &obj, IStr::constant_repo()) {
      Some(repo_obj) => (
        get_string_field(db, &repo_obj, IStr::constant_url()),
        get_string_field(db, &repo_obj, IStr::constant_root()),
      ),
      None => (None, None),
    },
  };

  // Extract vault.root_dir
  let root_dir =
    get_nested_string_field(db, &obj, IStr::constant_vault(), IStr::constant_root_dir())
      .map(|string| {
        if string.is_empty() || string == "." {
          root.clone()
        } else {
          root.join(string)
        }
      })
      .unwrap_or_else(|| root.clone());

  // Extract site fields
  let site = get_field(db, &obj, IStr::constant_site());
  let site_title = get_site_string(db, &site, IStr::constant_title()).unwrap_or_default();
  let site_description =
    get_site_string(db, &site, IStr::constant_description()).unwrap_or_default();
  let origin =
    get_site_string(db, &site, IStr::constant_origin()).map(|site| normalize_origin(&site));
  let lang = get_site_string(db, &site, IStr::constant_lang()).unwrap_or_else(|| "en".to_string());
  let base_path = get_site_string(db, &site, IStr::constant_base_path())
    .map(|site| normalize_base_path(&site))
    .unwrap_or_else(|| "/".to_string());
  let author = get_site_string(db, &site, IStr::constant_author());
  let license = get_site_string(db, &site, IStr::constant_license());
  let public_dir =
    get_site_string(db, &site, IStr::constant_public_dir()).unwrap_or_else(|| "public".to_string());
  // Extract theme fields
  let theme = get_field(db, &obj, IStr::constant_theme());
  let component_entries = extract_theme_components(db, &theme);
  let layout_config = extract_theme_layout(db, &theme);

  let nav = extract_nav(db, &site);
  if nav.len() > 4 {
    static WARN: Once = Once::new();
    WARN.call_once(|| {
      eprintln!(
        "[typedown] warning: site.nav has {} items (max recommended: 4)",
        nav.len()
      );
    });
  }

  VaultConfigResult::new(
    db,
    version,
    root_dir,
    base_path,
    origin,
    lang,
    site_title,
    site_description,
    repo_url,
    repo_root,
    author,
    license,
    public_dir,
    nav,
    component_entries,
    Some(layout_config),
    diagnostics,
  )
}

fn empty_config<'db>(
  db: &'db TypedownDatabase,
  root: &Path,
  diagnostics: Vec<TdDiagnostic>,
) -> VaultConfigResult<'db> {
  VaultConfigResult::new(
    db,
    String::new(),
    root.to_path_buf(),
    "/".to_string(),
    None,
    "en".to_string(),
    String::new(),
    String::new(),
    None,
    None,
    None,
    None,
    "public".to_string(),
    Vec::new(),
    Vec::new(),
    None,
    diagnostics,
  )
}

fn get_field<'db>(
  db: &'db TypedownDatabase,
  obj: &TdObjEnum<'db>,
  key: IStr,
) -> Option<TdObjEnum<'db>> {
  let field = obj.get_owned_field(db, key)?;

  if field.is_td_null_obj() {
    None
  } else {
    Some(field)
  }
}

fn get_string_field<'db>(
  db: &'db TypedownDatabase,
  obj: &TdObjEnum<'db>,
  key: IStr,
) -> Option<String> {
  get_field(db, obj, key).and_then(|obj| {
    obj
      .as_td_string_obj()
      .map(|string| string.value(db).value.as_str().to_string())
  })
}

fn get_nested_string_field<'db>(
  db: &'db TypedownDatabase,
  obj: &TdObjEnum<'db>,
  parent_key: IStr,
  child_key: IStr,
) -> Option<String> {
  let parent = get_field(db, obj, parent_key)?;
  get_string_field(db, &parent, child_key)
}

fn get_site_string<'db>(
  db: &'db TypedownDatabase,
  site: &Option<TdObjEnum<'db>>,
  key: IStr,
) -> Option<String> {
  site
    .as_ref()
    .and_then(|site| get_string_field(db, site, key))
}

fn extract_nav<'db>(
  db: &'db TypedownDatabase,
  site: &Option<TdObjEnum<'db>>,
) -> Vec<(String, String, Option<String>)> {
  let Some(site) = site else {
    return Vec::new();
  };
  let Some(list) = get_field(db, site, IStr::constant_nav()) else {
    return Vec::new();
  };
  let Some(list_obj) = list.as_td_list_obj() else {
    return Vec::new();
  };

  let mut items = Vec::new();
  let Some(length) = list_obj.len(db) else {
    return items;
  };
  for index in 0..length {
    let Some(item) = list_obj.get(db, index) else {
      continue;
    };
    let title = get_string_field(db, &item, IStr::constant_title()).unwrap_or_default();
    let link = get_string_field(db, &item, IStr::constant_link()).unwrap_or_default();
    let icon = get_field(db, &item, IStr::constant_icon()).and_then(|object| {
      object
        .as_td_icon_obj()
        .map(|icon| icon.value(db).lucide_name.as_str().to_string())
    });
    if !title.is_empty() && !link.is_empty() {
      items.push((title, link, icon));
    }
  }
  items
}

// Extract theme.components entries from the evaluated config object
fn extract_theme_components<'db>(
  db: &'db TypedownDatabase,
  theme: &Option<TdObjEnum<'db>>,
) -> Vec<CustomComponentEntry> {
  let Some(theme) = theme else {
    return Vec::new();
  };
  let Some(components) = get_field(db, theme, IStr::constant_components()) else {
    return Vec::new();
  };
  let Some(list) = components.as_td_list_obj() else {
    return Vec::new();
  };

  let mut entries = Vec::new();
  let Some(length) = list.len(db) else {
    return entries;
  };
  for index in 0..length {
    let Some(item) = list.get(db, index) else {
      continue;
    };

    // String item: folder path to scan for .vue files
    if let Some(path) = item
      .as_td_string_obj()
      .map(|string| string.value(db).value.as_str().to_string())
    {
      entries.push(CustomComponentEntry::Dir { path });
      continue;
    }

    // Mapping item: single {name: source} entry
    if let Some(product) = item.as_td_product_obj() {
      for key in product.value(db).fields.keys() {
        if let Some(source) = get_string_field(db, &item, key.clone()) {
          entries.push(CustomComponentEntry::Explicit {
            name: key.as_str().to_string(),
            source,
          });
        }
      }
    }
  }
  entries
}

// Extract theme.layout: string path or { slots: { name: component } }
fn extract_theme_layout<'db>(
  db: &'db TypedownDatabase,
  theme: &Option<TdObjEnum<'db>>,
) -> CustomLayoutConfig {
  let Some(theme) = theme else {
    return CustomLayoutConfig::default();
  };
  let Some(layout) = get_field(db, theme, IStr::constant_layout()) else {
    return CustomLayoutConfig::default();
  };

  // String form: theme.layout = "./path/to/Layout.vue"
  if let Some(path) = layout
    .as_td_string_obj()
    .map(|string| string.value(db).value.clone())
  {
    return CustomLayoutConfig {
      component: Some(path.as_str().to_string()),
      ..CustomLayoutConfig::default()
    };
  }

  // Object form: theme.layout = { component, slots, not_found }
  let component = get_string_field(db, &layout, IStr::constant_component());
  let not_found = get_string_field(db, &layout, IStr::constant_not_found());

  let mut slots = BTreeMap::new();
  if let Some(slots_obj) = get_field(db, &layout, IStr::constant_slots()) {
    // Try as dict first (dynamic keys), then as product (typed fields)
    let keys: Vec<IStr> = if let Some(dict) = slots_obj.as_td_dict_obj() {
      dict.value(db).entries.keys().cloned().collect()
    } else if let Some(product) = slots_obj.as_td_product_obj() {
      product.value(db).fields.keys().cloned().collect()
    } else {
      Vec::new()
    };

    for key in keys {
      if let Some(value) = get_string_field(db, &slots_obj, key.clone()) {
        slots.insert(key.as_str().to_string(), value);
      }
    }
  }

  CustomLayoutConfig {
    component,
    slots,
    not_found,
  }
}

// Normalize origin to include scheme, default to https
fn normalize_origin(raw: &str) -> String {
  let trimmed = raw.trim_end_matches('/');
  if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
    trimmed.to_string()
  } else {
    format!("https://{trimmed}")
  }
}

// Normalize and validate base_path
fn normalize_base_path(raw: &str) -> String {
  let trimmed = raw.trim_end_matches('/');
  let normalized = if trimmed.starts_with('/') {
    trimmed.to_string()
  } else {
    format!("/{trimmed}")
  };

  let is_valid = normalized.is_ascii()
    && !normalized.contains(' ')
    && !normalized.contains('#')
    && !normalized.contains('?');

  if is_valid {
    normalized
  } else {
    "/".to_string()
  }
}

#[cfg(test)]
mod tests;
