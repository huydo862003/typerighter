use crate::db::derived::evaluate::evaluate_node::evaluate_node;
use crate::db::derived::name_resolver::scope::get_file_runtime_scope;
use crate::db::derived::parse_file::parse_file;
use crate::tests::utils::diagnostic::render_diagnostics_section;
use crate::tests::utils::fixture::load_relative_vault;
use crate::tests::utils::obj::render_obj;
use std::collections::BTreeMap;
use std::collections::HashSet;

// out-of-bounds index emits IndexOutOfBounds diagnostic
#[test]
fn index_out_of_bounds_should_emit_diagnostic() {
  let (db, project, file) = load_relative_vault(file!(), "fixture", "index_oob.td");
  let root_node = parse_file(&db, project, file).value(&db).ast.clone();
  let entries = root_node
    .mapping_entries()
    .expect("expected mapping at top level");
  let field_nodes: BTreeMap<_, _> = entries.into_iter().collect();
  let file_scope = get_file_runtime_scope(&db, project, file);
  let output = ["list_oob", "str_oob"]
    .iter()
    .map(|field_name| {
      let result = evaluate_node(&db, field_nodes[*field_name].clone(), file_scope);
      let fields = result.value(&db);
      let value_str = match &fields.value {
        Some(obj) => render_obj(&db, obj, &mut HashSet::new(), false),
        None => "none".to_string(),
      };
      let diagnostics_str = render_diagnostics_section(&fields.diagnostics);
      format!("{field_name}:\n  value: {value_str}\n  {diagnostics_str}")
    })
    .collect::<Vec<_>>()
    .join("\n");
  assert_eq!(
    output,
    r#"list_oob:
  value: none
  diagnostics:
  index-out-of-bounds [27..29]: Index 99 is out of bounds for length 3
str_oob:
  value: none
  diagnostics:
  index-out-of-bounds [48..50]: Index 99 is out of bounds for length 5"#
  );
}
