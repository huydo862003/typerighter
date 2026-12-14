use std::collections::HashMap;
use std::path::Path;

use typedown_incremental::tasks::iter::{IntoParallelIterator, ParallelIterator};

use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::utils::{is_content_file, is_internal_file};
use typedown_types::path::normalize_path;

use crate::core::analysis::Analysis;
use crate::rpc::server::utils::build::build_sidebar_item;

use crate::rpc::contract::{RpcResult, TdSidebarItem};

pub(in crate::rpc::server) fn list_sidebar(analysis: &Analysis) -> RpcResult<Vec<TdSidebarItem>> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let config = get_vault_config(db, project).get();
  let root_dir = &config.value(db).root_dir;
  let files = &project.value(db).files;

  /* Collect eligible files before the parallel phase */
  let entries: Vec<_> = files
    .iter()
    .filter(|(path, _)| {
      path.starts_with(root_dir) && is_content_file(path) && !is_internal_file(path)
    })
    .map(|(path, file)| {
      let relative = normalize_path(path.strip_prefix(root_dir).unwrap_or(path));
      (relative, *file)
    })
    .collect();

  /* Build sidebar items in parallel, then apply cascade sequentially */
  let mut items: Vec<TdSidebarItem> = entries
    .into_par_iter()
    .filter_map(|(relative, file)| build_sidebar_item(db, project, file, &relative))
    .collect();

  apply_ssg_cascade(&mut items);

  Ok(items)
}

// Cascade SSG flags from index.td to all files in the same directory and subdirectories
fn apply_ssg_cascade(items: &mut [TdSidebarItem]) {
  let mut dir_overrides: HashMap<String, (bool, bool, bool)> = HashMap::new();
  for item in items.iter() {
    let path = Path::new(&item.filepath);
    let stem = path.file_stem().and_then(|stem| stem.to_str());
    if stem != Some("index") {
      continue;
    }
    let dir = path
      .parent()
      .and_then(|parent| parent.to_str())
      .unwrap_or("")
      .to_string();
    dir_overrides.insert(
      dir,
      (
        item.ssg.show_in_sidebar,
        item.ssg.show_in_search,
        item.ssg.crawlable,
      ),
    );
  }

  if dir_overrides.is_empty() {
    return;
  }

  for item in items.iter_mut() {
    let path = Path::new(&item.filepath);
    let mut current = path.parent();
    while let Some(dir) = current {
      let dir_str = dir.to_str().unwrap_or("");
      if let Some(&(sidebar, search, crawlable)) = dir_overrides.get(dir_str) {
        if !sidebar {
          item.ssg.show_in_sidebar = false;
        }
        if !search {
          item.ssg.show_in_search = false;
        }
        if !crawlable {
          item.ssg.crawlable = false;
        }
      }
      if dir_str.is_empty() {
        break;
      }
      current = dir.parent();
    }
  }
}
