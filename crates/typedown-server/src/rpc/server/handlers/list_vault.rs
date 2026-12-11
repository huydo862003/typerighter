use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::utils::{is_content_file, is_internal_file};
use typedown_types::path::normalize_path;

use crate::core::analysis::Analysis;

use crate::rpc::contract::RpcResult;

pub(in crate::rpc::server) fn list_vault(analysis: &Analysis) -> RpcResult<Vec<String>> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let config = get_vault_config(db, project);
  let root_dir = config.value(db).root_dir.clone();
  let files = project.value(db).files.clone();

  let mut result = Vec::new();
  for path in files.keys() {
    if !path.starts_with(&root_dir) {
      continue;
    }
    if !is_content_file(path) || is_internal_file(path) {
      continue;
    }
    let relative = path.strip_prefix(&root_dir).unwrap_or(path);
    result.push(normalize_path(relative));
  }

  Ok(result)
}
