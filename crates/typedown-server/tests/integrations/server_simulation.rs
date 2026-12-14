// Simulates RPC and LSP server sessions at the db level

use typedown_lang::db::TypedownDatabase;
use typedown_lang::db::derived::evaluate::evaluate_resource::evaluate_resource;
use typedown_lang::db::derived::name_resolver::file_symbol::file_symbol;
use typedown_lang::db::derived::parse_file::parse_file;
use typedown_lang::db::derived::typechecker::typecheck::typecheck;
use typedown_lang::db::types::{Project, ProjectRedNode};
use typedown_lang::integrations::export::{
  export_page_resource_html, export_page_resource_summary,
};

// Run the queries that an RPC server would run when serving a full site build
// Asserts that exports produce valid results
pub fn run_rpc_queries(db: &TypedownDatabase, project: Project) {
  let mut export_count = 0;
  for (path, file) in &project.value(db).files.clone() {
    if path.extension().and_then(|extension| extension.to_str()) != Some("td") {
      continue;
    }
    let _ = parse_file(db, project, *file).get();
    if let Some(symbol) = file_symbol(db, project, *file).get().value(db).value {
      let _ = evaluate_resource(db, symbol).get();
      if let Some(exported) = export_page_resource_html(db, project, *file) {
        assert!(
          !exported.header.is_null(),
          "export header should not be null for {}",
          path.display()
        );
        export_count += 1;
      }
      let _ = export_page_resource_summary(db, project, *file);
    }
  }
  assert!(
    export_count > 0,
    "at least one file should produce an export"
  );
}

// Run the queries that an LSP server would run when opening files
// Asserts that parse and typecheck produce results
pub fn run_lsp_queries(db: &TypedownDatabase, project: Project) {
  let mut file_count = 0;
  for (path, file) in &project.value(db).files.clone() {
    if path.extension().and_then(|extension| extension.to_str()) != Some("td") {
      continue;
    }
    let parse_result = parse_file(db, project, *file).get();
    assert!(
      !parse_result.value(db).ast.text().is_empty(),
      "parse result should have content for {}",
      path.display()
    );
    let root = parse_result.value(db).ast.node.clone();
    let _ = typecheck(db, ProjectRedNode::new(project, *file, root)).get();
    if let Some(symbol) = file_symbol(db, project, *file).get().value(db).value {
      let _ = evaluate_resource(db, symbol).get();
    }
    file_count += 1;
  }
  assert!(file_count > 0, "at least one .td file should exist");
}
