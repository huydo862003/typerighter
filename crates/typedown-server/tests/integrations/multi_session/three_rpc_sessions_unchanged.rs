use std::path::PathBuf;

use crate::server_simulation::{
  collect_type_errors, open_cached_session_db, run_cached_session_assert_no_errors,
  run_fresh_session, run_rpc_queries,
};
use crate::utils::{run_child_test, setup_project};

#[test]
fn multi_session_should_produce_no_type_errors_across_three_unchanged_rpc_sessions() {
  match std::env::var("SESSION").as_deref() {
    Ok("4") => {
      let project_dir = PathBuf::from(std::env::var("PROJECT").unwrap());
      let db = open_cached_session_db(&project_dir);
      run_rpc_queries(&db);
      let errors = collect_type_errors(&db);
      assert!(
        errors.is_empty(),
        "third RPC session should produce zero type errors, got:\n{}",
        errors.join("\n"),
      );
    }
    Ok("3") => {
      let project_dir = PathBuf::from(std::env::var("PROJECT").unwrap());
      run_cached_session_assert_no_errors(&project_dir, run_rpc_queries);
    }
    Ok("2") => {
      let project_dir = PathBuf::from(std::env::var("PROJECT").unwrap());
      run_cached_session_assert_no_errors(&project_dir, run_rpc_queries);
    }
    _ => {
      let (_tmp, project_dir) = setup_project();

      run_fresh_session(&project_dir, run_rpc_queries);

      // Run all child sessions sequentially from parent (no cascading spawns)
      let test_name = "multi_session::three_rpc_sessions_unchanged::multi_session_should_produce_no_type_errors_across_three_unchanged_rpc_sessions";
      let project_str = project_dir.to_str().unwrap();
      run_child_test(test_name, &[("SESSION", "2"), ("PROJECT", project_str)]);
      run_child_test(test_name, &[("SESSION", "3"), ("PROJECT", project_str)]);
      run_child_test(test_name, &[("SESSION", "4"), ("PROJECT", project_str)]);
    }
  }
}
