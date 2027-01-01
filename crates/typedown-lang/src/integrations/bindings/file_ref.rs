//! Reference resolution for fref interpolations and display names

use typedown_types::istr::IStr;
use typedown_types::string::split_pascal_case;

use crate::db::TypedownDatabase;
use crate::db::derived::evaluate::evaluate_resource::evaluate_resource;
use crate::db::derived::evaluate::evaluate_typ::evaluate_typ;
use crate::db::derived::get_vault_config::get_vault_config;
use crate::db::utils::prepend_base_path;

use crate::db::derived::name_resolver::file_symbol::file_symbol;
use crate::db::derived::name_resolver::referee::referee;
use crate::db::types::{File, Project, ProjectRedNode, Symbol, SymbolKind, TdRuntimeObj};
use crate::db::utils::{strip_content_extension, unslugify};
use crate::syntax::red::RedNode;

/// Resolved reference: display name and URL
pub struct ResolvedRef {
  pub name: String,
  pub url: String,
}

/// Resolve a symbol to a display name and URL
pub fn resolve_file_ref(
  db: &TypedownDatabase,
  project: Project,
  symbol: &Symbol,
) -> Option<ResolvedRef> {
  let name = resolve_display_name(db, project, symbol);

  match symbol.value(db).kind {
    SymbolKind::UserDefinedResource(_, target_file)
    | SymbolKind::UserDefinedSchema(_, target_file) => {
      let handle = target_file.value(db).handle.clone();
      let path = handle.path()?;
      let config = get_vault_config(db, project);
      let root_dir = config.value(db).root_dir.clone();
      let relative = path.strip_prefix(&root_dir).unwrap_or(path);
      let relative_string = relative.to_string_lossy();
      let without_ext = strip_content_extension(&relative_string);
      let url = prepend_base_path(&config.value(db).base_path, without_ext);
      Some(ResolvedRef { name, url })
    }
    SymbolKind::Asset(_, _, target_file) => {
      let handle = target_file.value(db).handle.clone();
      let path = handle.path()?;
      let config = get_vault_config(db, project);
      let root_dir = config.value(db).root_dir.clone();
      let relative = path.strip_prefix(&root_dir).unwrap_or(path);
      let url = prepend_base_path(&config.value(db).base_path, &relative.to_string_lossy());
      Some(ResolvedRef { name, url })
    }
    _ => None,
  }
}

/// Resolved fref target with display name, URL, optional icon, and image flag
pub struct FrefTarget {
  pub name: String,
  pub url: String,
  pub icon: Option<String>,
  pub is_image: bool,
}

/// Resolve a fref AST node to its full target: name, URL, icon, and image flag
pub fn resolve_fref_target(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
) -> Option<FrefTarget> {
  let project_node = ProjectRedNode::new(project, file, node.clone());
  let referee_result = referee(db, project_node);
  let target_symbol = referee_result.value(db).value?;
  let resolved = resolve_file_ref(db, project, &target_symbol)?;

  let is_image = matches!(
    target_symbol.value(db).kind,
    SymbolKind::Asset(asset_kind, _, _) if asset_kind.is_image()
  );

  let icon = if is_image {
    None
  } else {
    resolve_fref_icon(db, project, &target_symbol)
  };

  Some(FrefTarget {
    name: resolved.name,
    url: resolved.url,
    icon,
    is_image,
  })
}

// Resolve a fref interpolation to a markdown link string, returns None if the target cannot be resolved
pub fn try_resolve_fref(
  db: &TypedownDatabase,
  project: Project,
  file: File,
  node: &RedNode,
) -> Option<String> {
  let target = resolve_fref_target(db, project, file, node)?;

  if target.is_image {
    return Some(format!("![{}]({})", target.name, target.url));
  }

  let icon_html = target
    .icon
    .map(|name| format!("<LucideIcon name=\"{}\" />", name))
    .unwrap_or_default();

  Some(format!("{}[{}]({})", icon_html, target.name, target.url))
}

// Get the lucide icon name for a fref target from its evaluated resource or schema type
fn resolve_fref_icon(db: &TypedownDatabase, project: Project, symbol: &Symbol) -> Option<String> {
  match symbol.value(db).kind {
    SymbolKind::UserDefinedResource(_, target_file) => {
      let target_symbol = file_symbol(db, project, target_file).value(db).value?;
      let obj = evaluate_resource(db, target_symbol)
        .value(db)
        .value
        .clone()?;
      obj
        .get_builtin_field(db, IStr::constant_builtin_icon())
        .and_then(|obj| {
          obj
            .as_td_icon_obj()
            .map(|icon| icon.value(db).lucide_name.as_str().to_string())
        })
    }
    SymbolKind::UserDefinedSchema(_, _) => {
      let typ = evaluate_typ(db, *symbol).value(db).typ.clone()?;
      typ
        .get_builtin_field(db, IStr::constant_builtin_icon())
        .and_then(|obj| {
          obj
            .as_td_icon_obj()
            .map(|icon| icon.value(db).lucide_name.as_str().to_string())
        })
    }
    _ => None,
  }
}

/// Get the display label for a schema file: tries _label, falls back to PascalCase-split file stem
pub fn resolve_schema_label(db: &TypedownDatabase, project: Project, file: File) -> String {
  // Try _label from the schema type
  if let Some(symbol) = file_symbol(db, project, file).value(db).value
    && let Some(typ) = evaluate_typ(db, symbol).value(db).typ.clone()
    && let Some(label_obj) = typ.get_builtin_field(db, IStr::constant_builtin_label())
    && let Some(string_obj) = label_obj.as_td_string_obj()
  {
    return string_obj.value(db).value.as_str().to_string();
  }

  // Fall back to PascalCase split of file stem
  let handle = file.value(db).handle.clone();
  let stem = handle
    .path()
    .and_then(|path| path.file_stem())
    .and_then(|stem| stem.to_str())
    .unwrap_or("unknown");
  split_pascal_case(stem)
}

// Get a display name for a symbol: tries _label from the resource or schema type, falls back to file stem
fn resolve_display_name(db: &TypedownDatabase, project: Project, symbol: &Symbol) -> String {
  let kind = symbol.value(db).kind.clone();

  // Try _label from the evaluated resource or schema type
  match &kind {
    SymbolKind::UserDefinedResource(_, target_file) => {
      if let Some(target_symbol) = file_symbol(db, project, *target_file).value(db).value
        && let Some(obj) = evaluate_resource(db, target_symbol).value(db).value.clone()
        && let Some(label_obj) = obj.get_builtin_field(db, IStr::constant_builtin_label())
        && let Some(string_obj) = label_obj.as_td_string_obj()
      {
        return string_obj.value(db).value.as_str().to_string();
      }
    }
    SymbolKind::UserDefinedSchema(_, _) => {
      if let Some(typ) = evaluate_typ(db, *symbol).value(db).typ.clone()
        && let Some(label_obj) = typ.get_builtin_field(db, IStr::constant_builtin_label())
        && let Some(string_obj) = label_obj.as_td_string_obj()
      {
        return string_obj.value(db).value.as_str().to_string();
      }
    }
    _ => {}
  }

  // Fallback: file stem, or parent directory name for index files
  match &kind {
    SymbolKind::UserDefinedResource(_, target_file)
    | SymbolKind::UserDefinedSchema(_, target_file) => {
      let handle = target_file.value(db).handle.clone();
      let path = handle.path();
      let stem = path
        .and_then(|path| path.file_stem())
        .and_then(|stem| stem.to_str());

      match stem {
        Some("index") => path
          .and_then(|path| path.parent())
          .and_then(|parent| parent.file_name())
          .and_then(|name| name.to_str())
          .map(unslugify)
          .unwrap_or_else(|| "index".to_string()),
        Some(name) => unslugify(name),
        None => "unknown".to_string(),
      }
    }
    _ => symbol.name(db).to_string(),
  }
}
