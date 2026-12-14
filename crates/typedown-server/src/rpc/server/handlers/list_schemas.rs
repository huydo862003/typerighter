use typedown_incremental::tasks::iter::{IntoParallelIterator, ParallelIterator};

use typedown_lang::db::derived::get_vault_config::get_vault_config;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::types::SymbolKind;
use typedown_lang::db::utils::is_typ_file;

use crate::core::analysis::Analysis;

use crate::rpc::contract::RpcResult;

pub(in crate::rpc::server) fn list_schemas(analysis: &Analysis) -> RpcResult<Vec<String>> {
  let db = analysis.db.as_ref();
  let project = analysis.project;

  let config = get_vault_config(db, project).get();
  let root_dir = &config.value(db).root_dir;
  let files = &project.value(db).files;

  /* Collect .typ files before the parallel phase */
  let entries: Vec<_> = files
    .iter()
    .filter(|(path, _)| path.starts_with(&*root_dir) && is_typ_file(path))
    .map(|(_, file)| *file)
    .collect();

  /* Resolve schema symbols in parallel */
  let mut schemas: Vec<String> = entries
    .into_par_iter()
    .filter_map(|file| {
      let symbol = file_symbol(db, project, file)
        .spawn_task()
        .value(db)
        .value?;
      matches!(symbol.value(db).kind, SymbolKind::UserDefinedSchema(..)).then(|| symbol.name(db))
    })
    .collect();

  schemas.sort_unstable();
  Ok(schemas)
}
