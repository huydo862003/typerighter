use std::path::PathBuf;

use crate::server_simulation::{
  collect_type_errors, open_cached_session_db, run_fresh_session, run_lsp_queries, run_rpc_queries,
};
use crate::utils::{run_child_test, setup_project};

// RPC and LSP both dump caches, then a new session loads the latest
#[test]
fn multi_session_should_produce_no_type_errors_after_concurrent_rpc_and_lsp_dumps() {
  if std::env::var("SESSION").as_deref() == Ok("2") {
    let project_dir = PathBuf::from(std::env::var("PROJECT").unwrap());
    let db = open_cached_session_db(&project_dir);
    run_lsp_queries(&db);
    let errors = collect_type_errors(&db);
    assert!(
      errors.is_empty(),
      "session after RPC+LSP dumps should produce zero type errors, got:\n{}",
      errors.join("\n"),
    );
    return;
  }

  let (_tmp, project_dir) = setup_project();

  // RPC dumps, then LSP dumps (simulates concurrent, GC keeps only latest)
  run_fresh_session(&project_dir, run_rpc_queries);
  run_fresh_session(&project_dir, run_lsp_queries);

  run_child_test(
    "multi_session::concurrent_rpc_lsp::multi_session_should_produce_no_type_errors_after_concurrent_rpc_and_lsp_dumps",
    &[("SESSION", "2"), ("PROJECT", project_dir.to_str().unwrap())],
  );
}
