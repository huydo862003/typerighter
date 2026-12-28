use typedown_incremental::tasks::iter::{IntoParallelIterator, ParallelIterator};

use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::utils::{is_content_file, is_typ_file};
use typedown_lang::integrations::export::export_page_resource_html;

use crate::core::analysis::Analysis;
use crate::rpc::contract::{
  RpcResult, TdBuiltResource, TdFileMetadata, TdHeading, TdIcon, TdSeoMeta,
};
use crate::rpc::server::utils::build::get_schema_label;

/// Result of a full-vault compiler pass (benchmark only)
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::rpc::server) struct BenchmarkBuildAllResult {
  /// Number of content files processed
  pub file_count: u32,
  /// Built resources in vault order
  pub resources: Vec<TdBuiltResource>,
}

/// Build every content file in the vault in parallel
/// Only for benchmarking the compiler in isolation (no Vite SSG)
pub(in crate::rpc::server) fn benchmark_build_all(
  analysis: &Analysis,
) -> RpcResult<BenchmarkBuildAllResult> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let config = get_vault_config(db, project).get();
  let root_dir = &config.value(db).root_dir;
  let files = &project.value(db).files;

  let entries: Vec<_> = files
    .iter()
    .filter(|(path, _)| path.starts_with(&*root_dir) && is_content_file(path) && !is_typ_file(path))
    .map(|(_, &file)| file)
    .collect();

  let file_count = entries.len() as u32;

  let resources: Vec<TdBuiltResource> = entries
    .into_par_iter()
    .filter_map(|file| {
      let exported = export_page_resource_html(db, project, file)?;
      let schema_label = get_schema_label(db, project, exported.schema.as_deref());
      Some(TdBuiltResource {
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
    .collect();

  Ok(BenchmarkBuildAllResult {
    file_count,
    resources,
  })
}
