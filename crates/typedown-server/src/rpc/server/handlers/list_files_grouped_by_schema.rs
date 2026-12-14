use std::collections::BTreeMap;

use typedown_incremental::tasks::iter::{IntoParallelIterator, ParallelIterator};

use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::utils::{is_content_file, is_internal_file};
use typedown_lang::integrations::export::export_page_resource_summary;
use typedown_types::path::normalize_path;

use crate::core::analysis::Analysis;
use crate::rpc::server::utils::build::get_schema_label;

use crate::rpc::contract::{RpcResult, TdContentSummary, TdFileMetadata, TdIcon};

pub(in crate::rpc::server) fn list_files_grouped_by_schema(
  analysis: &Analysis,
) -> RpcResult<BTreeMap<String, Vec<TdContentSummary>>> {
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
      (
        normalize_path(path.strip_prefix(root_dir).unwrap_or(path)),
        *file,
      )
    })
    .collect();

  /* Export summaries in parallel, then group sequentially */
  let summaries: Vec<_> = entries
    .into_par_iter()
    .filter_map(|(relative, file)| {
      let summary = export_page_resource_summary(db, project, file)?;
      let group_key = summary.schema.clone().unwrap_or_default();
      let schema_label = get_schema_label(db, project, summary.schema.as_deref());
      Some((
        group_key,
        TdContentSummary {
          filepath: relative,
          schema: summary.schema,
          schema_label,
          label: summary.label,
          icon: summary.icon.map(|icon| TdIcon { name: icon.name }),
          header: summary.header,
          excerpt: summary.excerpt,
          file_metadata: TdFileMetadata {
            mtime_secs: summary.metadata.mtime_secs,
            ctime_secs: summary.metadata.ctime_secs,
          },
        },
      ))
    })
    .collect();

  let mut groups: BTreeMap<String, Vec<TdContentSummary>> = BTreeMap::new();
  for (group_key, summary) in summaries {
    groups.entry(group_key).or_default().push(summary);
  }

  Ok(groups)
}
