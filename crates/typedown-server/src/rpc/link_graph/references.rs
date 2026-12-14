use std::collections::{HashMap, HashSet};

use typedown_incremental::tasks::iter::{IntoParallelIterator, ParallelIterator};
use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::name_resolver::resolution_index::resolution_index;
use typedown_lang::db::types::{File, Project};

use super::Edge;

// Collect fref links between pages via the resolution index
pub fn collect_edges(
  db: &TypedownDatabase,
  project: Project,
  visible: &HashMap<String, File>,
  visible_paths: &HashSet<String>,
) -> Vec<Edge> {
  /* Build definition_id -> path map sequentially before the parallel phase */
  let definition_id_to_path: HashMap<String, String> = visible
    .iter()
    .filter_map(|(relative, file)| {
      let sym = file_symbol(db, project, *file).get().value(db).value?;
      Some((sym.definition_id(db).to_string(), relative.clone()))
    })
    .collect();

  let entries: Vec<_> = visible
    .iter()
    .map(|(relative, file)| (relative.clone(), *file))
    .collect();

  /* Resolve outbound references per file in parallel */
  entries
    .into_par_iter()
    .flat_map(|(relative, file)| {
      let index = resolution_index(db, project, file).spawn_task();
      index
        .definition_ids(db)
        .into_iter()
        .filter_map(|definition_id| {
          let target = definition_id_to_path.get(&definition_id)?;
          if *target == relative || !visible_paths.contains(target) {
            return None;
          }
          Some(Edge {
            source: relative.clone(),
            target: target.clone(),
            kind: "reference",
          })
        })
        .collect::<Vec<_>>()
    })
    .collect()
}
