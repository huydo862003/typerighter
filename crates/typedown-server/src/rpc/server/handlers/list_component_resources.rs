use typedown_incremental::tasks::iter::{IntoParallelIterator, ParallelIterator};

use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::utils::is_content_file;
use typedown_lang::integrations::export::export_component_resources;
use typedown_types::path::normalize_path;

use crate::core::analysis::Analysis;

use crate::rpc::contract::RpcResult;

pub(in crate::rpc::server) fn list_component_resources(
  analysis: &Analysis,
  component_type: &str,
) -> RpcResult<Vec<serde_json::Value>> {
  let db = analysis.db.as_ref();
  let project = analysis.project;
  let config = get_vault_config(db, project).get();
  let root_dir = &config.value(db).root_dir;
  let files = &project.value(db).files;

  /* Collect eligible files before the parallel phase */
  let entries: Vec<_> = files
    .iter()
    .filter(|(path, _)| path.starts_with(root_dir) && is_content_file(path))
    .map(|(path, file)| {
      (
        normalize_path(path.strip_prefix(root_dir).unwrap_or(path)),
        *file,
      )
    })
    .collect();

  /* Export component resources in parallel */
  let result: Vec<serde_json::Value> = entries
    .into_par_iter()
    .flat_map(|(relative, file)| {
      export_component_resources(db, project, file)
        .into_iter()
        .filter(|resource| resource.component_type == component_type)
        .map(|resource| {
          serde_json::json!({
            "type": resource.component_type,
            "filepath": relative.clone(),
            "fields": resource.fields,
          })
        })
        .collect::<Vec<_>>()
    })
    .collect();

  Ok(result)
}
