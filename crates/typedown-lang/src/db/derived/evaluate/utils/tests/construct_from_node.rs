use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::db::derived::evaluate::utils::construct_from_node;
use crate::db::derived::get_builtin_typs::{
  get_never_typ, get_number_typ, get_string_typ, get_sum_typ,
};
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::derived::parse_file::parse_file;
use crate::db::types::{File, FileHandle, FileMetadata, LazyTyp, Project, TdStaticTyp, TdTypEnum};
use crate::db::{QueryStorage, TypedownDatabase};
use crate::tests::utils::diagnostic::format_diagnostics;
use crate::tests::utils::obj::render_obj;
use crate::tests::utils::typ::format_typ;

/* construct_from_node */

// sum and never types have no runtime type while string literal nodes evaluate cleanly
#[test]
fn construct_from_node_should_evaluate_string_literal_without_diagnostics() {
  let content = "\"hello\"\n";
  let mut db = TypedownDatabase {
    storage: QueryStorage::default(),
  };
  let sum_typ: TdTypEnum<'_> = get_sum_typ(
    &db,
    vec![
      LazyTyp::eager(get_string_typ(&db).get().into()),
      LazyTyp::eager(get_number_typ(&db).get().into()),
    ],
  )
  .get()
  .into();
  let never_typ: TdTypEnum = get_never_typ(&db).get().into();

  let sum_runtime = match sum_typ.runtime_typ(&db) {
    Some(runtime) => format!("Some({})", format_typ(&db, &runtime)),
    None => "None".to_string(),
  };
  let never_runtime = match never_typ.runtime_typ(&db) {
    Some(runtime) => format!("Some({})", format_typ(&db, &runtime)),
    None => "None".to_string(),
  };

  let file = File::new(
    &mut db,
    FileHandle::Content(
      PathBuf::from("test.td"),
      content.to_string(),
      FileMetadata::default(),
    ),
  );
  let project = Project::new(&mut db, PathBuf::from("/vault"), HashMap::new(), None);
  let root_node = parse_file(&db, project, file).get().value(&db).ast.clone();

  let mut diagnostics = vec![];
  let scope = get_file_runtime_scope(&db, project, file).get();
  let obj = construct_from_node(&db, root_node, scope, &mut diagnostics);
  let obj_str = match obj {
    Some(value) => format!(
      "Some({})",
      render_obj(&db, &value, &mut HashSet::new(), false)
    ),
    None => "None".to_string(),
  };

  let output = format!(
    r#"sum_runtime: {sum_runtime}
never_runtime: {never_runtime}
obj: {obj_str}
{}"#,
    format_diagnostics(&diagnostics, None)
  );

  assert_eq!(
    output,
    r#"sum_runtime: None
never_runtime: None
obj: Some(product({}) {})
(no diagnostics)"#
  );
}
