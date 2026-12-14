use typedown_incremental::tasks::iter::{IntoParallelIterator, ParallelIterator};

use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::integrations::export::export_page_resource_html;

use crate::core::analysis::Analysis;
use crate::rpc::server::utils::build::get_schema_label;

use crate::rpc::contract::{
  RpcError, RpcResult, TdBuiltResource, TdFileMetadata, TdHeading, TdIcon, TdSeoMeta,
};

pub(in crate::rpc::server) fn build_file(
  analysis: &Analysis,
  file_path: &str,
) -> RpcResult<TdBuiltResource> {
  let mut results = build_files(analysis, &[file_path.to_string()])?;
  Ok(results.swap_remove(0))
}

pub(in crate::rpc::server) fn build_files(
  analysis: &Analysis,
  file_paths: &[String],
) -> RpcResult<Vec<TdBuiltResource>> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let config = get_vault_config(db, project).get();
  let root_dir = config.value(db).root_dir.clone();
  let files = project.value(db).files.clone();

  /* Resolve file handles sequentially before the parallel phase */
  let resolved: RpcResult<Vec<(usize, _)>> = file_paths
    .iter()
    .enumerate()
    .map(|(index, entry)| {
      let path = root_dir.join(entry.as_str());
      let file = files
        .get(&path)
        .ok_or_else(|| RpcError::invalid_params(format!("File not found: {entry}")))?;
      Ok((index, *file))
    })
    .collect();
  let resolved = resolved?;

  /* Export and render each file in parallel */
  resolved
    .into_par_iter()
    .map(|(index, file)| {
      let entry = &file_paths[index];
      let exported = export_page_resource_html(db, project, file)
        .ok_or_else(|| RpcError::invalid_params(format!("File is not a resource: {entry}")))?;

      let schema_label = get_schema_label(db, project, exported.schema.as_deref());

      Ok(TdBuiltResource {
        schema: exported.schema,
        schema_label,
        label: exported.label,
        icon: exported.icon.map(|icon| TdIcon { name: icon.name }),
        header: exported.header,
        content: exported.content,
        headings: exported
          .headings
          .into_iter()
          .map(|heading| TdHeading {
            level: heading.level,
            title: heading.title,
            title_html: heading.title_html,
            slug: heading.slug,
          })
          .collect(),
        title: exported.title,
        excerpt: exported.excerpt,
        file_metadata: TdFileMetadata {
          mtime_secs: exported.metadata.mtime_secs,
          ctime_secs: exported.metadata.ctime_secs,
        },
        seo_metadata: exported.seo_metadata.map(|metadata| TdSeoMeta {
          title: metadata.title,
          description: metadata.description,
          image: metadata.image,
          lang: metadata.lang,
        }),
        show_in_sidebar: exported.ssg_flags.show_in_sidebar,
        show_in_search: exported.ssg_flags.show_in_search,
        crawlable: exported.ssg_flags.crawlable,
      })
    })
    .collect()
}
