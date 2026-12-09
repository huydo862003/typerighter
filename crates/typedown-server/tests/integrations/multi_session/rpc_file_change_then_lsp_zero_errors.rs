use std::path::PathBuf;

use crate::server_simulation::{
  collect_type_errors, open_cached_session_db, run_fresh_session, run_lsp_queries, run_rpc_queries,
};
use crate::utils::{run_child_test, setup_project};

#[test]
fn multi_session_should_produce_no_type_errors_from_rpc_to_lsp_after_file_change() {
  if std::env::var("SESSION").as_deref() == Ok("2") {
    let project_dir = PathBuf::from(std::env::var("PROJECT").unwrap());
    let db = open_cached_session_db(&project_dir);
    run_lsp_queries(&db);
    let errors = collect_type_errors(&db);
    assert!(
      errors.is_empty(),
      "RPC then file change then LSP should produce zero type errors, got:\n{}",
      errors.join("\n"),
    );
    return;
  }

  let (_tmp, project_dir) = setup_project();

  run_fresh_session(&project_dir, run_rpc_queries);

  // Modify a content file between RPC and LSP sessions
  let target = project_dir.join("vault/people/alice.td");
  let original = std::fs::read_to_string(&target).unwrap();
  std::fs::write(&target, format!("{original}\n<!-- changed -->\n")).unwrap();

  run_child_test(
    "multi_session::rpc_file_change_then_lsp_zero_errors::multi_session_should_produce_no_type_errors_from_rpc_to_lsp_after_file_change",
    &[("SESSION", "2"), ("PROJECT", project_dir.to_str().unwrap())],
  );
}
